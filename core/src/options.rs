//! What one batch asks for: format, quality, overwrite, workers, size caps.
//!
//! The desktop app fills this from its settings. The CLI fills it from flags.
//! The phone server will fill its own copy from fixed, safe values. Keeping the
//! same struct everywhere is what stops the three entry points drifting apart.

use std::path::Path;

/// The image format written to disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// JPEG, quality 95 and 4:4:4 by default. The normal choice for websites.
    Jpeg,
    /// WebP, lossless in this build. Small files, no visible quality loss.
    Webp,
    /// PNG, lossless. Largest files, useful for screenshots and graphics.
    Png,
}

impl OutputFormat {
    /// File extension without the dot.
    pub fn extension(self) -> &'static str {
        match self {
            OutputFormat::Jpeg => "jpg",
            OutputFormat::Webp => "webp",
            OutputFormat::Png => "png",
        }
    }

    /// Human label used by the CLI and the UI.
    pub fn label(self) -> &'static str {
        match self {
            OutputFormat::Jpeg => "JPEG",
            OutputFormat::Webp => "WebP",
            OutputFormat::Png => "PNG",
        }
    }

    /// Parse `jpeg`, `jpg`, `webp` or `png`, case-insensitively.
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "jpeg" | "jpg" => Some(OutputFormat::Jpeg),
            "webp" => Some(OutputFormat::Webp),
            "png" => Some(OutputFormat::Png),
            _ => None,
        }
    }
}

/// All the knobs for one conversion run.
#[derive(Debug, Clone)]
pub struct ConvertOptions {
    /// Output format.
    pub format: OutputFormat,

    /// JPEG quality, 1 to 100. Ignored by WebP (lossless) and PNG.
    pub quality: u8,

    /// Re-convert files whose target already exists.
    pub overwrite: bool,

    /// How many files to convert in parallel.
    pub workers: usize,

    /// Refuse files bigger than this before reading them into memory.
    pub max_file_bytes: u64,

    /// Refuse images bigger than this many pixels. Guards against decompression bombs.
    pub max_pixels: u64,

    /// Soft memory cap the decoder will honour while working.
    pub max_memory_bytes: u64,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            format: OutputFormat::Jpeg,
            quality: 95,
            overwrite: false,
            workers: default_workers(),
            // An iPhone HEIC is under 10 MB. 64 MB leaves room for camera
            // bursts and future phones without letting a hostile file in.
            max_file_bytes: 64 * 1024 * 1024,
            // 64 megapixels covers the 48 MP iPhone sensor with headroom.
            max_pixels: 64_000_000,
            // Per-file decoder cap. 512 MB is above a full 48 MP RGBA frame
            // (about 192 MB) but low enough that a bomb cannot eat the machine.
            max_memory_bytes: 512 * 1024 * 1024,
        }
    }
}

impl ConvertOptions {
    /// Build options for a batch with a specific format.
    pub fn with_format(format: OutputFormat) -> Self {
        Self {
            format,
            ..Self::default()
        }
    }

    /// Quality clamped to the range encoders accept, so a bad caller cannot
    /// make `jpeg-encoder` panic.
    pub fn quality(&self) -> u8 {
        self.quality.clamp(1, 100)
    }
}

/// Default parallelism: one worker per core, minus one for the UI, capped at 4.
///
/// The cap matters. Each file holds a full RGBA frame (about 48 MB for 12 MP)
/// plus encoder buffers. Four workers keep peak RAM around 250 MB, inside the
/// 500 MB budget in `docs/03-implementation.md`. Using every core would trade
/// a small speed win for a large memory spike.
pub fn default_workers() -> usize {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2);
    cores.saturating_sub(1).clamp(1, 4)
}

/// Convenience for callers that only have a path: does this look like HEIC?
pub fn is_heic_path(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "heic" | "heif"))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_names() {
        assert_eq!(OutputFormat::parse("JPG"), Some(OutputFormat::Jpeg));
        assert_eq!(OutputFormat::parse("webp"), Some(OutputFormat::Webp));
        assert_eq!(OutputFormat::parse("PNG"), Some(OutputFormat::Png));
        assert_eq!(OutputFormat::parse("gif"), None);
    }

    #[test]
    fn quality_is_clamped() {
        let low = ConvertOptions {
            quality: 0,
            ..ConvertOptions::default()
        };
        assert_eq!(low.quality(), 1);

        let high = ConvertOptions {
            quality: 255,
            ..ConvertOptions::default()
        };
        assert_eq!(high.quality(), 100);
    }

    #[test]
    fn heic_extensions_are_case_insensitive() {
        assert!(is_heic_path(Path::new("a.HEIC")));
        assert!(is_heic_path(Path::new("b.heif")));
        assert!(!is_heic_path(Path::new("c.jpg")));
    }
}
