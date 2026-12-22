use std::path::{Component, Path};

use imagesize::ImageType;

use super::picture;
use crate::project::Project;
use crate::{Result, messages};

const ICON_BYTES: u64 = 256 * 1024;
const VECTOR_BYTES: u64 = 64 * 1024;
const SCREENSHOT_BYTES: u64 = 1024 * 1024;
const VIDEO_BYTES: u64 = 8 * 1024 * 1024;

fn is_inside_assets(file: &str) -> bool {
    let path = Path::new(file);
    let plain = path
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    let safe = file
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b));
    plain && safe && path.starts_with("assets") && path.components().count() > 1
}

fn extension(file: &str) -> &str {
    file.rsplit_once('.').map_or("", |(_, extension)| extension)
}

fn read(project: &Project, file: &str, limit: u64) -> Result<Vec<u8>> {
    if !is_inside_assets(file) {
        return Err(messages::file_outside_assets(file));
    }
    let path = project.root.join(file);
    let found = path
        .canonicalize()
        .ok()
        .filter(|real| real.is_file())
        .ok_or_else(|| messages::listed_file_missing(file))?;
    let assets = project.root.join("assets").canonicalize();
    if !assets.is_ok_and(|assets| found.starts_with(assets)) {
        return Err(messages::file_outside_assets(file));
    }
    let size = std::fs::metadata(&found).map_or(u64::MAX, |data| data.len());
    if size > limit {
        return Err(messages::listed_file_too_large(file, limit / 1024));
    }
    std::fs::read(&found).map_err(|_| messages::listed_file_missing(file))
}

/// The width and height of a PNG or WebP picture whose content fits its name.
fn dimensions(file: &str, bytes: &[u8]) -> Result<(usize, usize)> {
    let wanted = match extension(file) {
        "png" => ImageType::Png,
        "webp" => ImageType::Webp,
        _ => return Err(messages::wrong_file_type(file, ".png or .webp")),
    };
    let size = imagesize::image_type(bytes)
        .ok()
        .filter(|found| *found == wanted)
        .and_then(|_| imagesize::blob_size(bytes).ok());
    size.map(|size| (size.width, size.height))
        .ok_or_else(|| messages::broken_file(file))
}

pub(super) fn icon(project: &Project, file: &str) -> Result<()> {
    if extension(file) == "svg" {
        let bytes = read(project, file, VECTOR_BYTES)?;
        return picture::check_vector(file, &bytes);
    }
    let bytes = read(project, file, ICON_BYTES)?;
    let (width, height) = dimensions(file, &bytes)?;
    if width == height && (128..=1024).contains(&width) {
        Ok(())
    } else {
        let rule = "square, from 128x128 to 1024x1024";
        Err(messages::wrong_dimensions(file, width, height, rule))
    }
}

pub(super) fn screenshot(project: &Project, file: &str) -> Result<()> {
    let bytes = read(project, file, SCREENSHOT_BYTES)?;
    let (width, height) = dimensions(file, &bytes)?;
    if (640..=3840).contains(&width) && (360..=2400).contains(&height) {
        Ok(())
    } else {
        let rule = "from 640x360 to 3840x2400";
        Err(messages::wrong_dimensions(file, width, height, rule))
    }
}

pub(super) fn video(project: &Project, file: &str) -> Result<()> {
    if extension(file) != "mp4" {
        return Err(messages::wrong_file_type(file, ".mp4"));
    }
    let bytes = read(project, file, VIDEO_BYTES)?;
    if bytes.get(4..8) == Some(b"ftyp") {
        Ok(())
    } else {
        Err(messages::broken_file(file))
    }
}
