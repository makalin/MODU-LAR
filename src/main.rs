use std::collections::hash_map::DefaultHasher;
use std::env;
use std::fmt::{self, Display};
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), AppError> {
    let mut cli = Cli::parse(env::args().skip(1).collect())?;
    if cli.tui {
        launch_tui(&mut cli)?;
    }

    execute_command(&cli)
}

fn execute_command(cli: &Cli) -> Result<(), AppError> {
    match &cli.command {
        Command::Render => {
            let source = required_source(cli)?;
            let output_dir = cli.output_dir();
            let brief = extract_brief(
                &source,
                cli.module,
                cli.render,
                cli.layout_density,
                cli.mood,
                cli.seed_override,
            );
            let artifact = synthesize_layout(&brief, &output_dir)?;
            print_summary(&brief, &artifact);
        }
        Command::Analyze => {
            let source = required_source(cli)?;
            let brief = extract_brief(
                &source,
                cli.module,
                cli.render,
                cli.layout_density,
                cli.mood,
                cli.seed_override,
            );
            print_analysis(&brief);
        }
        Command::Prompt => {
            let source = required_source(cli)?;
            let brief = extract_brief(
                &source,
                cli.module,
                cli.render,
                cli.layout_density,
                cli.mood,
                cli.seed_override,
            );
            let output_dir = cli.output_dir();
            let path = export_prompt_only(&brief, &output_dir)?;
            println!("prompt exported: {}", path.display());
        }
        Command::Batch => run_batch(cli)?,
        Command::Modules => print_modules_catalog(),
    }

    Ok(())
}

fn required_source(cli: &Cli) -> Result<String, AppError> {
    cli.source
        .clone()
        .ok_or_else(|| AppError::Args("missing --source. Use --tui for interactive mode.".into()))
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Module {
    Kitchen,
    Living,
    Bedroom,
    Vagabond,
}

impl Module {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "kitchen" | "core-k" => Some(Self::Kitchen),
            "living" | "living-room" | "core-l" => Some(Self::Living),
            "bedroom" | "core-b" => Some(Self::Bedroom),
            "vagabond" | "van" | "caravan" | "core-v" => Some(Self::Vagabond),
            _ => None,
        }
    }

    fn variants() -> &'static [&'static str] {
        &["kitchen", "living", "bedroom", "vagabond"]
    }

    fn all() -> [Self; 4] {
        [Self::Kitchen, Self::Living, Self::Bedroom, Self::Vagabond]
    }

    fn profile(self) -> &'static str {
        match self {
            Self::Kitchen => "Professional workflow triangle, hardwearing surfaces, serviceable storage.",
            Self::Living => "Social seating, layered ambient lighting, flexible media and conversation zones.",
            Self::Bedroom => "Rest-focused geometry, low visual noise, soft material transitions.",
            Self::Vagabond => "High-efficiency micro-living, transformable furniture, compact wet and dry zoning.",
        }
    }
}

impl Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Kitchen => "kitchen",
            Self::Living => "living",
            Self::Bedroom => "bedroom",
            Self::Vagabond => "vagabond",
        };
        f.write_str(text)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum RenderQuality {
    Draft,
    Standard,
    HighRes,
}

impl RenderQuality {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "draft" | "low" => Some(Self::Draft),
            "standard" | "medium" => Some(Self::Standard),
            "high-res" | "highres" | "high" => Some(Self::HighRes),
            _ => None,
        }
    }

    fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Draft => (640, 384),
            Self::Standard => (960, 576),
            Self::HighRes => (1440, 864),
        }
    }
}

impl Display for RenderQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Draft => "draft",
            Self::Standard => "standard",
            Self::HighRes => "high-res",
        };
        f.write_str(text)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum LayoutDensity {
    Compact,
    Balanced,
    Airy,
}

impl LayoutDensity {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "compact" => Some(Self::Compact),
            "balanced" | "standard" => Some(Self::Balanced),
            "airy" | "open" => Some(Self::Airy),
            _ => None,
        }
    }

    fn variants() -> &'static [&'static str] {
        &["compact", "balanced", "airy"]
    }

    fn description(self) -> &'static str {
        match self {
            Self::Compact => "Prioritize capacity and functional adjacency over open circulation.",
            Self::Balanced => "Balance storage, circulation, and visual calm.",
            Self::Airy => "Open the layout, reduce visual mass, and emphasize breathing room.",
        }
    }
}

impl Display for LayoutDensity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Compact => "compact",
            Self::Balanced => "balanced",
            Self::Airy => "airy",
        };
        f.write_str(text)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Mood {
    Calm,
    Warm,
    Editorial,
    Futuristic,
}

impl Mood {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "calm" => Some(Self::Calm),
            "warm" => Some(Self::Warm),
            "editorial" => Some(Self::Editorial),
            "futuristic" => Some(Self::Futuristic),
            _ => None,
        }
    }

    fn variants() -> &'static [&'static str] {
        &["calm", "warm", "editorial", "futuristic"]
    }

    fn description(self) -> &'static str {
        match self {
            Self::Calm => "Muted tonal shifts, soft transitions, and restrained contrast.",
            Self::Warm => "Inviting materials, honeyed neutrals, and approachable light.",
            Self::Editorial => "Sharper contrast, sculptural silhouettes, and photographable detail.",
            Self::Futuristic => "Cleaner edges, cooler highlights, and high-efficiency detailing.",
        }
    }
}

impl Display for Mood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Calm => "calm",
            Self::Warm => "warm",
            Self::Editorial => "editorial",
            Self::Futuristic => "futuristic",
        };
        f.write_str(text)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Command {
    Render,
    Analyze,
    Prompt,
    Batch,
    Modules,
}

impl Command {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "render" => Some(Self::Render),
            "analyze" => Some(Self::Analyze),
            "prompt" => Some(Self::Prompt),
            "batch" => Some(Self::Batch),
            "modules" => Some(Self::Modules),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Cli {
    command: Command,
    module: Module,
    source: Option<String>,
    output: Option<PathBuf>,
    render: RenderQuality,
    layout_density: LayoutDensity,
    mood: Mood,
    seed_override: Option<u64>,
    batch_modules: bool,
    tui: bool,
}

impl Cli {
    fn parse(args: Vec<String>) -> Result<Self, AppError> {
        if args.iter().any(|arg| arg == "--help" || arg == "-h") {
            print_help();
            process::exit(0);
        }

        let mut cli = Self {
            command: Command::Render,
            module: Module::Vagabond,
            source: None,
            output: None,
            render: RenderQuality::Standard,
            layout_density: LayoutDensity::Balanced,
            mood: Mood::Calm,
            seed_override: None,
            batch_modules: false,
            tui: false,
        };

        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "--command" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .ok_or_else(|| AppError::Args("expected a value after --command".into()))?;
                    cli.command = Command::parse(value).ok_or_else(|| {
                        AppError::Args(
                            "invalid command. Use render, analyze, prompt, batch, or modules"
                                .into(),
                        )
                    })?;
                }
                "--module" => {
                    index += 1;
                    let value = args.get(index).ok_or_else(|| {
                        AppError::Args("expected a value after --module".into())
                    })?;
                    cli.module = Module::parse(value).ok_or_else(|| {
                        AppError::Args(format!(
                            "invalid module '{value}'. Use one of: {}",
                            Module::variants().join(", ")
                        ))
                    })?;
                }
                "--source" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .ok_or_else(|| AppError::Args("expected a value after --source".into()))?;
                    cli.source = Some(value.clone());
                }
                "--output" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .ok_or_else(|| AppError::Args("expected a value after --output".into()))?;
                    cli.output = Some(PathBuf::from(value));
                }
                "--render" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .ok_or_else(|| AppError::Args("expected a value after --render".into()))?;
                    cli.render = RenderQuality::parse(value).ok_or_else(|| {
                        AppError::Args(
                            "invalid render value. Use draft, standard, or high-res".into(),
                        )
                    })?;
                }
                "--density" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .ok_or_else(|| AppError::Args("expected a value after --density".into()))?;
                    cli.layout_density = LayoutDensity::parse(value).ok_or_else(|| {
                        AppError::Args(format!(
                            "invalid density '{value}'. Use one of: {}",
                            LayoutDensity::variants().join(", ")
                        ))
                    })?;
                }
                "--mood" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .ok_or_else(|| AppError::Args("expected a value after --mood".into()))?;
                    cli.mood = Mood::parse(value).ok_or_else(|| {
                        AppError::Args(format!(
                            "invalid mood '{value}'. Use one of: {}",
                            Mood::variants().join(", ")
                        ))
                    })?;
                }
                "--seed" => {
                    index += 1;
                    let value = args
                        .get(index)
                        .ok_or_else(|| AppError::Args("expected a value after --seed".into()))?;
                    cli.seed_override = Some(value.parse::<u64>().map_err(|_| {
                        AppError::Args(format!("invalid seed '{value}'. Use an unsigned integer."))
                    })?);
                }
                "--all-modules" => cli.batch_modules = true,
                "--tui" => cli.tui = true,
                unexpected => {
                    return Err(AppError::Args(format!(
                        "unknown argument '{unexpected}'. Use --help for usage."
                    )));
                }
            }
            index += 1;
        }

        Ok(cli)
    }

    fn output_dir(&self) -> PathBuf {
        self.output.clone().unwrap_or_else(|| PathBuf::from("output"))
    }
}

#[derive(Debug)]
struct DesignBrief {
    module: Module,
    render: RenderQuality,
    density: LayoutDensity,
    mood: Mood,
    source: String,
    palette: [Rgb; 4],
    materials: Vec<&'static str>,
    lighting: &'static str,
    structural_prompt: &'static str,
    focal_points: Vec<&'static str>,
    seed: u64,
}

#[derive(Debug)]
struct ArtifactPaths {
    image: PathBuf,
    metadata: PathBuf,
    prompt: PathBuf,
    report: PathBuf,
}

#[derive(Clone, Copy, Debug)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

impl Rgb {
    fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    fn blend(self, other: Self, factor: f32) -> Self {
        let mix = |a: u8, b: u8| -> u8 {
            ((a as f32) + ((b as f32) - (a as f32)) * factor)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
        }
    }
}

fn print_help() {
    println!(
        "\
MODU-LAR

Usage:
  modu-lar [--command <command>] [--module <module>] [--source <url>] [--output <dir>] [--render <quality>] [--density <density>] [--mood <mood>] [--seed <n>] [--all-modules] [--tui]

Commands:
  render    Generate PNG, metadata, prompt, and design report
  analyze   Print palette, materials, constraints, and layout reasoning
  prompt    Export only the prompt text artifact
  batch     Render multiple modules from one source
  modules   Print the built-in module catalog

Flags:
  --module       kitchen | living | bedroom | vagabond
  --source       Pinterest board URL or any inspiration URL
  --output       Output directory for artifacts (default: ./output)
  --render       draft | standard | high-res (default: standard)
  --density      compact | balanced | airy (default: balanced)
  --mood         calm | warm | editorial | futuristic (default: calm)
  --seed         Override deterministic source seed
  --all-modules  For batch mode, render every module instead of one module
  --tui          Launch interactive terminal prompts before execution
  --help         Show this help text"
    );
}

fn launch_tui(cli: &mut Cli) -> Result<(), AppError> {
    println!("MODU-LAR interactive session");
    println!("Zero-Clutter Principle engaged.\n");

    cli.command = prompt_command(&cli.command)?;
    if !matches!(cli.command, Command::Modules) {
        cli.module = prompt_module(cli.module)?;
    }
    if matches!(cli.command, Command::Batch) {
        let answer = prompt("Render every module? (y/n)", Some("y"))?;
        cli.batch_modules = matches!(answer.to_ascii_lowercase().as_str(), "y" | "yes");
    }
    if !matches!(cli.command, Command::Modules) && cli.source.is_none() {
        cli.source = Some(prompt("Source board URL", None)?);
    }
    if cli.output.is_none() && !matches!(cli.command, Command::Analyze | Command::Modules) {
        let output = prompt("Output directory", Some("output"))?;
        cli.output = Some(PathBuf::from(output));
    }

    cli.render = prompt_render(cli.render)?;
    cli.layout_density = prompt_density(cli.layout_density)?;
    cli.mood = prompt_mood(cli.mood)?;
    Ok(())
}

fn prompt_command(current: &Command) -> Result<Command, AppError> {
    println!("Commands:");
    for (index, item) in ["render", "analyze", "prompt", "batch", "modules"]
        .iter()
        .enumerate()
    {
        println!("  {}. {}", index + 1, item);
    }

    let default = match current {
        Command::Render => "render",
        Command::Analyze => "analyze",
        Command::Prompt => "prompt",
        Command::Batch => "batch",
        Command::Modules => "modules",
    };
    let answer = prompt("Select command", Some(default))?;
    if let Ok(choice) = answer.parse::<usize>() {
        let name = ["render", "analyze", "prompt", "batch", "modules"]
            .get(choice.saturating_sub(1))
            .copied();
        if let Some(name) = name {
            return Command::parse(name)
                .ok_or_else(|| AppError::Args(format!("invalid command selection '{answer}'")));
        }
    }

    Command::parse(&answer)
        .ok_or_else(|| AppError::Args(format!("invalid command selection '{answer}'")))
}

fn prompt_module(current: Module) -> Result<Module, AppError> {
    println!("Modules:");
    for (index, variant) in Module::variants().iter().enumerate() {
        println!("  {}. {}", index + 1, variant);
    }

    let answer = prompt("Select module", Some(&current.to_string()))?;
    if let Ok(choice) = answer.parse::<usize>() {
        if let Some(name) = Module::variants().get(choice.saturating_sub(1)) {
            if let Some(module) = Module::parse(name) {
                return Ok(module);
            }
        }
    }

    Module::parse(&answer)
        .ok_or_else(|| AppError::Args(format!("invalid module selection '{answer}'")))
}

fn prompt_render(current: RenderQuality) -> Result<RenderQuality, AppError> {
    let answer = prompt("Render quality (draft|standard|high-res)", Some(&current.to_string()))?;
    RenderQuality::parse(&answer)
        .ok_or_else(|| AppError::Args(format!("invalid render selection '{answer}'")))
}

fn prompt_density(current: LayoutDensity) -> Result<LayoutDensity, AppError> {
    let answer = prompt("Layout density (compact|balanced|airy)", Some(&current.to_string()))?;
    LayoutDensity::parse(&answer)
        .ok_or_else(|| AppError::Args(format!("invalid density selection '{answer}'")))
}

fn prompt_mood(current: Mood) -> Result<Mood, AppError> {
    let answer = prompt("Mood (calm|warm|editorial|futuristic)", Some(&current.to_string()))?;
    Mood::parse(&answer).ok_or_else(|| AppError::Args(format!("invalid mood selection '{answer}'")))
}

fn prompt(label: &str, default: Option<&str>) -> Result<String, AppError> {
    match default {
        Some(value) => print!("{label} [{value}]: "),
        None => print!("{label}: "),
    }
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        default
            .map(|value| value.to_string())
            .ok_or_else(|| AppError::Args(format!("{label} is required")))
    } else {
        Ok(trimmed.to_string())
    }
}

fn extract_brief(
    source: &str,
    module: Module,
    render: RenderQuality,
    density: LayoutDensity,
    mood: Mood,
    seed_override: Option<u64>,
) -> DesignBrief {
    let seed = seed_override.unwrap_or_else(|| stable_hash(&(source, module, render, density, mood)));
    let base = tint_for_mood(color_from_seed(seed), mood, 0);
    let accent = tint_for_mood(color_from_seed(seed.rotate_left(13)), mood, 1);
    let neutral = tint_for_mood(
        color_from_seed(seed.rotate_left(29)).blend(
            Rgb {
                r: 230,
                g: 225,
                b: 215,
            },
            0.55,
        ),
        mood,
        2,
    );
    let anchor = tint_for_mood(
        color_from_seed(seed.rotate_left(47)).blend(
            Rgb {
                r: 48,
                g: 52,
                b: 58,
            },
            0.35,
        ),
        mood,
        3,
    );

    let (materials, lighting, structural_prompt, focal_points) = match module {
        Module::Kitchen => (
            vec!["brushed steel", "microcement", "matte oak", "ribbed glass"],
            "task-focused pendants with reflected under-cabinet glow",
            "maximize prep adjacency, keep circulation open, and privilege durable service zones",
            vec!["service wall", "prep counter", "compact island"],
        ),
        Module::Living => (
            vec!["linen upholstery", "oak veneer", "travertine", "smoked glass"],
            "layered cove lighting with warm side lamps",
            "prioritize conversation geometry, visual softness, and adaptable social seating",
            vec!["seating cluster", "low media wall", "textured rug field"],
        ),
        Module::Bedroom => (
            vec!["washed cotton", "soft wool", "light ash", "lime plaster"],
            "dim indirect wall wash with low-glare bedside lighting",
            "reduce visual noise, favor calm symmetry, and emphasize restorative comfort",
            vec!["headboard wall", "floating side tables", "soft bench edge"],
        ),
        Module::Vagabond => (
            vec!["birch plywood", "anodized aluminum", "compact laminate", "weatherproof textile"],
            "compact skylight daylight with efficient integrated strips",
            "compress utilities, keep clear convertible pathways, and treat storage as architecture",
            vec!["galley spine", "convertible berth", "upper storage run"],
        ),
    };

    DesignBrief {
        module,
        render,
        density,
        mood,
        source: source.to_string(),
        palette: [base, accent, neutral, anchor],
        materials,
        lighting,
        structural_prompt,
        focal_points,
        seed,
    }
}

fn tint_for_mood(color: Rgb, mood: Mood, index: usize) -> Rgb {
    match mood {
        Mood::Calm => color.blend(Rgb { r: 214, g: 220, b: 224 }, 0.18 + index as f32 * 0.03),
        Mood::Warm => color.blend(Rgb { r: 214, g: 176, b: 124 }, 0.14 + index as f32 * 0.04),
        Mood::Editorial => color.blend(Rgb { r: 36, g: 36, b: 42 }, 0.08 + index as f32 * 0.02),
        Mood::Futuristic => color.blend(Rgb { r: 110, g: 180, b: 220 }, 0.10 + index as f32 * 0.03),
    }
}

fn synthesize_layout(brief: &DesignBrief, output_dir: &Path) -> Result<ArtifactPaths, AppError> {
    fs::create_dir_all(output_dir)?;

    let timestamp = unix_timestamp();
    let stem = format!(
        "{}_{}_{}_{}_{}",
        brief.module, brief.render, brief.density, brief.mood, timestamp
    );
    let image_path = output_dir.join(format!("{stem}.png"));
    let metadata_path = output_dir.join(format!("{stem}.json"));
    let prompt_path = output_dir.join(format!("{stem}.prompt.txt"));
    let report_path = output_dir.join(format!("{stem}.report.txt"));

    let prompt = build_prompt(brief);
    let metadata = build_metadata_json(brief, &image_path, &prompt_path, &report_path);
    let report = build_room_report(brief);
    let pixels = render_preview(brief);

    write_png(&image_path, pixels.width, pixels.height, &pixels.data)?;
    fs::write(&metadata_path, metadata)?;
    fs::write(&prompt_path, prompt)?;
    fs::write(&report_path, report)?;

    Ok(ArtifactPaths {
        image: image_path,
        metadata: metadata_path,
        prompt: prompt_path,
        report: report_path,
    })
}

fn export_prompt_only(brief: &DesignBrief, output_dir: &Path) -> Result<PathBuf, AppError> {
    fs::create_dir_all(output_dir)?;
    let timestamp = unix_timestamp();
    let path = output_dir.join(format!(
        "{}_{}_{}_{}_{}.prompt.txt",
        brief.module, brief.render, brief.density, brief.mood, timestamp
    ));
    fs::write(&path, build_prompt(brief))?;
    Ok(path)
}

fn run_batch(cli: &Cli) -> Result<(), AppError> {
    let source = required_source(cli)?;
    let output_dir = cli.output_dir();
    let modules = if cli.batch_modules {
        Module::all().to_vec()
    } else {
        vec![cli.module]
    };

    for module in modules {
        let brief = extract_brief(
            &source,
            module,
            cli.render,
            cli.layout_density,
            cli.mood,
            cli.seed_override,
        );
        let artifact = synthesize_layout(&brief, &output_dir)?;
        print_summary(&brief, &artifact);
        println!();
    }
    Ok(())
}

fn build_prompt(brief: &DesignBrief) -> String {
    format!(
        "module: {}\nrender: {}\ndensity: {}\nmood: {}\nsource: {}\nseed: {}\npalette: {}, {}, {}, {}\nmaterials: {}\nlighting: {}\nconstraint profile: {}\ndensity strategy: {}\nmood direction: {}\nfocal points: {}\ncomposition: hyper-realistic interior visualization, editorial architectural photography, premium detail, coherent spatial logic",
        brief.module,
        brief.render,
        brief.density,
        brief.mood,
        brief.source,
        brief.seed,
        brief.palette[0].hex(),
        brief.palette[1].hex(),
        brief.palette[2].hex(),
        brief.palette[3].hex(),
        brief.materials.join(", "),
        brief.lighting,
        brief.structural_prompt,
        brief.density.description(),
        brief.mood.description(),
        brief.focal_points.join(", "),
    )
}

fn build_room_report(brief: &DesignBrief) -> String {
    format!(
        "MODU-LAR Room Report\n\nmodule: {}\nrender: {}\ndensity: {}\nmood: {}\nsource: {}\nseed: {}\n\npalette\n- {}\n- {}\n- {}\n- {}\n\nmaterials\n- {}\n- {}\n- {}\n- {}\n\nlighting\n{}\n\nlayout intent\n{}\n\nspatial strategy\n{}\n\nmood direction\n{}\n\nfocal points\n- {}\n- {}\n- {}\n",
        brief.module,
        brief.render,
        brief.density,
        brief.mood,
        brief.source,
        brief.seed,
        brief.palette[0].hex(),
        brief.palette[1].hex(),
        brief.palette[2].hex(),
        brief.palette[3].hex(),
        brief.materials[0],
        brief.materials[1],
        brief.materials[2],
        brief.materials[3],
        brief.lighting,
        brief.structural_prompt,
        brief.density.description(),
        brief.mood.description(),
        brief.focal_points[0],
        brief.focal_points[1],
        brief.focal_points[2],
    )
}

fn build_metadata_json(
    brief: &DesignBrief,
    image_path: &Path,
    prompt_path: &Path,
    report_path: &Path,
) -> String {
    format!(
        concat!(
            "{{\n",
            "  \"module\": \"{}\",\n",
            "  \"render\": \"{}\",\n",
            "  \"density\": \"{}\",\n",
            "  \"mood\": \"{}\",\n",
            "  \"source\": \"{}\",\n",
            "  \"seed\": {},\n",
            "  \"palette\": [\"{}\", \"{}\", \"{}\", \"{}\"],\n",
            "  \"materials\": [\"{}\", \"{}\", \"{}\", \"{}\"],\n",
            "  \"lighting\": \"{}\",\n",
            "  \"constraint_profile\": \"{}\",\n",
            "  \"density_strategy\": \"{}\",\n",
            "  \"mood_direction\": \"{}\",\n",
            "  \"focal_points\": [\"{}\", \"{}\", \"{}\"],\n",
            "  \"artifacts\": {{\n",
            "    \"image\": \"{}\",\n",
            "    \"prompt\": \"{}\",\n",
            "    \"report\": \"{}\"\n",
            "  }}\n",
            "}}\n"
        ),
        brief.module,
        brief.render,
        brief.density,
        brief.mood,
        escape_json(&brief.source),
        brief.seed,
        brief.palette[0].hex(),
        brief.palette[1].hex(),
        brief.palette[2].hex(),
        brief.palette[3].hex(),
        brief.materials[0],
        brief.materials[1],
        brief.materials[2],
        brief.materials[3],
        escape_json(brief.lighting),
        escape_json(&brief.profile_string()),
        escape_json(brief.density.description()),
        escape_json(brief.mood.description()),
        brief.focal_points[0],
        brief.focal_points[1],
        brief.focal_points[2],
        escape_json(&image_path.display().to_string()),
        escape_json(&prompt_path.display().to_string()),
        escape_json(&report_path.display().to_string())
    )
}

impl DesignBrief {
    fn profile_string(&self) -> String {
        format!("{}; {}", self.module.profile(), self.structural_prompt)
    }
}

fn print_analysis(brief: &DesignBrief) {
    println!("MODU-LAR analysis");
    println!("module: {}", brief.module);
    println!("render: {}", brief.render);
    println!("density: {}", brief.density);
    println!("mood: {}", brief.mood);
    println!("source: {}", brief.source);
    println!("seed: {}", brief.seed);
    println!(
        "palette: {}, {}, {}, {}",
        brief.palette[0].hex(),
        brief.palette[1].hex(),
        brief.palette[2].hex(),
        brief.palette[3].hex()
    );
    println!("materials: {}", brief.materials.join(", "));
    println!("lighting: {}", brief.lighting);
    println!("constraint profile: {}", brief.profile_string());
    println!("density strategy: {}", brief.density.description());
    println!("mood direction: {}", brief.mood.description());
    println!("focal points: {}", brief.focal_points.join(", "));
}

fn print_modules_catalog() {
    println!("MODU-LAR module catalog");
    for module in Module::all() {
        println!("{module}: {}", module.profile());
    }
}

fn escape_json(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => {
                let code = ch as u32;
                escaped.push_str(&format!("\\u{:04X}", code));
            }
            _ => escaped.push(ch),
        }
    }
    escaped
}

struct ImageBuffer {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

fn render_preview(brief: &DesignBrief) -> ImageBuffer {
    let (width, height) = brief.render.dimensions();
    let mut data = vec![0_u8; (width * height * 3) as usize];

    for y in 0..height {
        let y_ratio = y as f32 / (height.saturating_sub(1).max(1)) as f32;
        for x in 0..width {
            let x_ratio = x as f32 / (width.saturating_sub(1).max(1)) as f32;
            let top = brief.palette[0].blend(brief.palette[1], x_ratio);
            let bottom = brief.palette[2].blend(brief.palette[3], x_ratio);
            let mut color = top.blend(bottom, y_ratio);

            let central_band = ((x_ratio - 0.5).abs() * 1.8).clamp(0.0, 1.0);
            color = color.blend(brief.palette[2], 1.0 - central_band);

            if y > height / 3 && y < (height * 4 / 5) {
                let room_depth = ((y_ratio - 0.33) / 0.47).clamp(0.0, 1.0);
                color = color.blend(brief.palette[3], room_depth * 0.18);
            }
            if matches!(brief.mood, Mood::Editorial) {
                let vignette = (((x_ratio - 0.5).powi(2) + (y_ratio - 0.5).powi(2)) * 1.8)
                    .clamp(0.0, 1.0);
                color = color.blend(brief.palette[3], vignette * 0.20);
            }

            let idx = ((y * width + x) * 3) as usize;
            data[idx] = color.r;
            data[idx + 1] = color.g;
            data[idx + 2] = color.b;
        }
    }

    draw_frame(&mut data, width, height, brief.palette[3]);
    draw_horizon(&mut data, width, height, brief.palette[2], brief.palette[3]);
    draw_module_geometry(&mut data, width, height, brief);

    ImageBuffer { width, height, data }
}

fn draw_frame(data: &mut [u8], width: u32, height: u32, color: Rgb) {
    let border = (width.min(height) / 48).max(4);
    for y in 0..height {
        for x in 0..width {
            if x < border || y < border || x >= width - border || y >= height - border {
                put_pixel(data, width, x, y, color);
            }
        }
    }
}

fn draw_horizon(data: &mut [u8], width: u32, height: u32, floor: Rgb, wall: Rgb) {
    let split = height * 5 / 8;
    for y in split..height {
        let blend = (y - split) as f32 / (height - split).max(1) as f32;
        let line = floor.blend(wall, blend * 0.3);
        for x in 0..width {
            put_pixel(data, width, x, y, line);
        }
    }
}

fn draw_module_geometry(data: &mut [u8], width: u32, height: u32, brief: &DesignBrief) {
    match brief.module {
        Module::Kitchen => draw_kitchen(data, width, height, brief),
        Module::Living => draw_living(data, width, height, brief),
        Module::Bedroom => draw_bedroom(data, width, height, brief),
        Module::Vagabond => draw_vagabond(data, width, height, brief),
    }
}

fn draw_rect(data: &mut [u8], width: u32, x0: u32, y0: u32, x1: u32, y1: u32, color: Rgb) {
    for y in y0.min(y1)..y0.max(y1) {
        for x in x0.min(x1)..x0.max(x1) {
            put_pixel(data, width, x, y, color);
        }
    }
}

fn draw_kitchen(data: &mut [u8], width: u32, height: u32, brief: &DesignBrief) {
    let counter = brief.palette[3];
    let facade = brief.palette[0].blend(brief.palette[2], 0.4);
    let accent = brief.palette[1];
    let island_height = match brief.density {
        LayoutDensity::Compact => height * 23 / 40,
        LayoutDensity::Balanced => height * 9 / 16,
        LayoutDensity::Airy => height * 3 / 5,
    };
    draw_rect(data, width, width / 7, island_height, width * 6 / 7, height * 11 / 16, counter);
    draw_rect(data, width, width / 6, height / 3, width / 3, height * 9 / 16, facade);
    draw_rect(data, width, width * 2 / 3, height / 3, width * 5 / 6, height * 9 / 16, facade);
    draw_rect(data, width, width * 11 / 24, height / 4, width * 13 / 24, height * 9 / 16, accent);
}

fn draw_living(data: &mut [u8], width: u32, height: u32, brief: &DesignBrief) {
    let sofa = brief.palette[0].blend(brief.palette[2], 0.35);
    let rug = brief.palette[1].blend(brief.palette[2], 0.45);
    let table = brief.palette[3];
    let sofa_left = match brief.density {
        LayoutDensity::Compact => width / 6,
        LayoutDensity::Balanced => width / 5,
        LayoutDensity::Airy => width / 4,
    };
    draw_rect(data, width, sofa_left, height * 9 / 16, width - sofa_left, height * 3 / 4, sofa);
    draw_rect(data, width, width / 4, height * 3 / 4, width * 3 / 4, height * 7 / 8, rug);
    draw_rect(data, width, width * 7 / 16, height * 5 / 8, width * 9 / 16, height * 11 / 16, table);
}

fn draw_bedroom(data: &mut [u8], width: u32, height: u32, brief: &DesignBrief) {
    let bed = brief.palette[0].blend(brief.palette[2], 0.3);
    let headboard = brief.palette[3];
    let throw = brief.palette[1];
    let bed_width = match brief.density {
        LayoutDensity::Compact => width / 5,
        LayoutDensity::Balanced => width / 4,
        LayoutDensity::Airy => width / 3,
    };
    draw_rect(data, width, bed_width, height * 7 / 16, width - bed_width, height * 13 / 16, bed);
    draw_rect(data, width, bed_width, height / 3, width - bed_width, height * 7 / 16, headboard);
    draw_rect(data, width, width / 3, height * 5 / 8, width * 2 / 3, height * 11 / 16, throw);
}

fn draw_vagabond(data: &mut [u8], width: u32, height: u32, brief: &DesignBrief) {
    let cabin = brief.palette[0].blend(brief.palette[2], 0.25);
    let galley = brief.palette[3];
    let berth = brief.palette[1].blend(brief.palette[2], 0.25);
    let galley_width = match brief.density {
        LayoutDensity::Compact => width / 3,
        LayoutDensity::Balanced => width / 4,
        LayoutDensity::Airy => width / 5,
    };
    draw_rect(data, width, width / 8, height / 3, width * 7 / 8, height * 3 / 4, cabin);
    draw_rect(data, width, width / 8, height / 3, width / 8 + galley_width, height * 3 / 4, galley);
    draw_rect(data, width, width * 5 / 9, height * 7 / 16, width * 7 / 8, height * 3 / 4, berth);
    draw_rect(data, width, width * 3 / 8, height / 4, width * 5 / 8, height / 3, brief.palette[2]);
}

fn put_pixel(data: &mut [u8], width: u32, x: u32, y: u32, color: Rgb) {
    let idx = ((y * width + x) * 3) as usize;
    if idx + 2 < data.len() {
        data[idx] = color.r;
        data[idx + 1] = color.g;
        data[idx + 2] = color.b;
    }
}

fn write_png(path: &Path, width: u32, height: u32, rgb_data: &[u8]) -> Result<(), AppError> {
    let expected = (width * height * 3) as usize;
    if rgb_data.len() != expected {
        return Err(AppError::Png("pixel buffer length does not match image dimensions".into()));
    }

    let mut png = Vec::new();
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    append_chunk(&mut png, b"IHDR", &ihdr);

    let stride = (width * 3) as usize;
    let mut raw = Vec::with_capacity((stride + 1) * height as usize);
    for row in 0..height as usize {
        raw.push(0);
        let start = row * stride;
        raw.extend_from_slice(&rgb_data[start..start + stride]);
    }

    let compressed = zlib_store(&raw);
    append_chunk(&mut png, b"IDAT", &compressed);
    append_chunk(&mut png, b"IEND", &[]);

    fs::write(path, png)?;
    Ok(())
}

fn append_chunk(target: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    target.extend_from_slice(&(data.len() as u32).to_be_bytes());
    target.extend_from_slice(kind);
    target.extend_from_slice(data);

    let mut crc_input = Vec::with_capacity(kind.len() + data.len());
    crc_input.extend_from_slice(kind);
    crc_input.extend_from_slice(data);
    target.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

fn zlib_store(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut offset = 0;
    while offset < raw.len() {
        let remaining = raw.len() - offset;
        let block_len = remaining.min(65_535);
        let final_block = offset + block_len >= raw.len();
        out.push(if final_block { 0x01 } else { 0x00 });

        let len = block_len as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(&raw[offset..offset + block_len]);
        offset += block_len;
    }
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg() & 0xEDB8_8320;
            crc = (crc >> 1) ^ mask;
        }
    }
    !crc
}

fn adler32(bytes: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65_521;
    let mut a = 1_u32;
    let mut b = 0_u32;
    for &byte in bytes {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

fn stable_hash<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn color_from_seed(seed: u64) -> Rgb {
    Rgb {
        r: ((seed >> 16) & 0xFF) as u8,
        g: ((seed >> 8) & 0xFF) as u8,
        b: (seed & 0xFF) as u8,
    }
}

fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn print_summary(brief: &DesignBrief, artifact: &ArtifactPaths) {
    println!("MODU-LAR synthesis complete");
    println!("module: {}", brief.module);
    println!("render: {}", brief.render);
    println!("density: {}", brief.density);
    println!("mood: {}", brief.mood);
    println!(
        "palette: {}, {}, {}, {}",
        brief.palette[0].hex(),
        brief.palette[1].hex(),
        brief.palette[2].hex(),
        brief.palette[3].hex()
    );
    println!("image: {}", artifact.image.display());
    println!("metadata: {}", artifact.metadata.display());
    println!("prompt: {}", artifact.prompt.display());
    println!("report: {}", artifact.report.display());
}

#[derive(Debug)]
enum AppError {
    Args(String),
    Io(io::Error),
    Png(String),
}

impl Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Args(message) => f.write_str(message),
            Self::Io(error) => Display::fmt(error, f),
            Self::Png(message) => f.write_str(message),
        }
    }
}

impl From<io::Error> for AppError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_arguments() {
        let cli = Cli::parse(vec![
            "--command".into(),
            "prompt".into(),
            "--module".into(),
            "living".into(),
            "--source".into(),
            "https://example.com/board".into(),
            "--render".into(),
            "high-res".into(),
            "--output".into(),
            "renders".into(),
            "--density".into(),
            "airy".into(),
            "--mood".into(),
            "editorial".into(),
            "--seed".into(),
            "12".into(),
        ])
        .expect("cli should parse");

        assert_eq!(cli.command, Command::Prompt);
        assert!(matches!(cli.module, Module::Living));
        assert!(matches!(cli.render, RenderQuality::HighRes));
        assert!(matches!(cli.layout_density, LayoutDensity::Airy));
        assert!(matches!(cli.mood, Mood::Editorial));
        assert_eq!(cli.seed_override, Some(12));
        assert_eq!(cli.source.as_deref(), Some("https://example.com/board"));
        assert_eq!(cli.output.as_deref(), Some(Path::new("renders")));
    }

    #[test]
    fn writes_valid_png_signature() {
        let path = env::temp_dir().join("modu-lar-test.png");
        let data = vec![
            255, 0, 0, 0, 255, 0, //
            0, 0, 255, 255, 255, 255,
        ];

        write_png(&path, 2, 2, &data).expect("png should be written");
        let bytes = fs::read(&path).expect("png should be readable");
        let _ = fs::remove_file(&path);

        assert!(bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));
        assert!(bytes.windows(4).any(|chunk| chunk == b"IHDR"));
        assert!(bytes.windows(4).any(|chunk| chunk == b"IDAT"));
        assert!(bytes.windows(4).any(|chunk| chunk == b"IEND"));
    }

    #[test]
    fn prompt_includes_new_controls() {
        let brief = extract_brief(
            "https://example.com/source",
            Module::Kitchen,
            RenderQuality::Standard,
            LayoutDensity::Compact,
            Mood::Warm,
            Some(42),
        );
        let prompt = build_prompt(&brief);
        assert!(prompt.contains("density: compact"));
        assert!(prompt.contains("mood: warm"));
        assert!(prompt.contains("focal points:"));
    }

    #[test]
    fn json_escape_handles_control_characters() {
        let escaped = escape_json("a\tb\r\n\"\\");
        assert_eq!(escaped, "a\\tb\\r\\n\\\"\\\\");
    }
}
