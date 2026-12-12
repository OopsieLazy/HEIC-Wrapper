//! `heic-drop` — the command-line front end for the conversion core.
//!
//! This exists so the engine can be tested on 316 real photos before a window
//! exists. The desktop app will call the same library functions with the same
//! options; nothing here is a separate implementation.

use clap::{Parser, ValueEnum};
use heic_drop_core::options::OutputFormat;
use heic_drop_core::paths::output_root;
use heic_drop_core::{convert_batch, ConvertOptions, Progress, Status};
use std::io::Write;
use std::path::PathBuf;

/// Convert HEIC photos to JPEG, WebP or PNG.
#[derive(Debug, Parser)]
#[command(name = "heic-drop", version, about)]
struct Cli {
    /// HEIC files or folders to convert.
    #[arg(required = true)]
    inputs: Vec<PathBuf>,

    /// Output root. Default: Desktop/HEIC Converted.
    #[arg(short, long)]
    out: Option<PathBuf>,

    /// Image format to write.
    #[arg(short, long, value_enum, default_value_t = FormatArg::Jpeg)]
    format: FormatArg,

    /// JPEG quality, 1-100. Ignored by WebP and PNG.
    #[arg(short, long, default_value_t = 95, value_parser = clap::value_parser!(u8).range(1..=100))]
    quality: u8,

    /// Convert files that already exist instead of skipping them.
    #[arg(long)]
    overwrite: bool,

    /// Files converted at once. Default: one per core, capped at 4.
    #[arg(short, long)]
    workers: Option<usize>,
}

/// CLI spelling of the output format.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum FormatArg {
    /// JPEG, quality 95 and 4:4:4 by default.
    #[value(alias = "jpg")]
    Jpeg,
    /// WebP, lossless in this build.
    Webp,
    /// PNG, lossless.
    Png,
}

impl From<FormatArg> for OutputFormat {
    fn from(value: FormatArg) -> Self {
        match value {
            FormatArg::Jpeg => OutputFormat::Jpeg,
            FormatArg::Webp => OutputFormat::Webp,
            FormatArg::Png => OutputFormat::Png,
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("heic-drop: {error}");
        std::process::exit(1);
    }
}

/// Parse flags, convert, print a summary.
fn run() -> heic_drop_core::Result<()> {
    let cli = Cli::parse();

    let root = match cli.out {
        Some(path) => path,
        None => output_root()?,
    };

    let mut opts = ConvertOptions::with_format(cli.format.into());
    opts.quality = cli.quality;
    opts.overwrite = cli.overwrite;
    if let Some(workers) = cli.workers {
        opts.workers = workers.max(1);
    }

    if opts.format == OutputFormat::Webp {
        println!("Note: WebP is lossless in this build, so --quality is ignored.");
    }
    println!(
        "Converting with {} | quality {} | {} worker(s)",
        opts.format.label(),
        if opts.format == OutputFormat::Jpeg {
            opts.quality().to_string()
        } else {
            "lossless".to_string()
        },
        opts.workers
    );

    let report = convert_batch(&cli.inputs, &root, &opts, print_progress)?;

    if report.files.is_empty() {
        println!(
            "No HEIC photos found in the given path(s).{}",
            if report.videos > 0 {
                format!(" Ignored {} video clip(s).", report.videos)
            } else {
                String::new()
            }
        );
        return Ok(());
    }

    println!();
    println!(
        "Done in {:.1}s -> {}",
        report.elapsed.as_secs_f64(),
        report.batch_dir.display()
    );
    println!(
        "{} converted, {} skipped, {} failed",
        report.converted(),
        report.skipped(),
        report.failed()
    );
    if report.videos > 0 {
        println!("Ignored {} Live Photo video clip(s).", report.videos);
    }
    if report.unreadable > 0 {
        println!("{} entries could not be read.", report.unreadable);
    }

    let failures: Vec<_> = report
        .files
        .iter()
        .filter(|file| file.status == Status::Error)
        .collect();
    if !failures.is_empty() {
        eprintln!("\nThese files failed:");
        for file in failures {
            eprintln!(
                "  - {}: {}",
                file.source.display(),
                file.message.as_deref().unwrap_or("unknown error")
            );
        }
    }

    // Non-zero exit lets scripts notice a partly failed batch.
    if report.failed() > 0 {
        std::process::exit(1);
    }
    Ok(())
}

/// Draw a one-line progress bar, overwritten in place.
///
/// The callback runs one file at a time, so no locking is needed here.
fn print_progress(progress: Progress) {
    let width = 24;
    let filled = progress
        .done
        .saturating_mul(width)
        .checked_div(progress.total)
        .unwrap_or(width)
        .min(width);
    let bar = format!("{}{}", "#".repeat(filled), "-".repeat(width - filled));
    let name = progress
        .source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = truncate(&name, 36);

    print!(
        "\r[{bar}] {}/{}  {:<9}  {name:<36}",
        progress.done,
        progress.total,
        progress.status.as_str()
    );
    let _ = std::io::stdout().flush();
}

/// Cut a long filename to `max` characters, adding an ellipsis.
fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let kept: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{kept}…")
}
