//! A plugin whose page shows an area it draws itself.

use std::path::Path;

pub const SCRIPT: &str = r#"import type { SurfaceArea } from '@a-cloud/ui/surface'
import { sized } from './shared/size.ts'
import './editor.css'

export default function draw(surface: SurfaceArea<{ title: string }>): void {
  const heading = document.createElement('h1')
  heading.textContent = surface.data.title
  heading.style.fontSize = sized(20)
  document.body.append(heading)
}
"#;

pub const STYLE: &str = "@font-face { font-family: Hand; src: url('assets/fonts/hand.woff2') }\nh1 { font-family: Hand }\n";

const PAGE: &str = r#"import { Page, Surface, definePlugin } from '@a-cloud/ui'

function Notes() {
  return (
    <Page title="Notes">
      <Surface name="editor" label="Editor" data={{ title: 'Plan' }} />
    </Page>
  )
}

definePlugin({ views: { Notes } })
"#;

pub fn write(folder: &Path, path: &str, text: &str) -> std::io::Result<()> {
    let path = folder.join(path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, text)
}

pub fn add(folder: &Path) -> std::io::Result<()> {
    write(folder, "page/index.tsx", PAGE)?;
    write(folder, "surface/editor.ts", SCRIPT)?;
    write(folder, "surface/editor.css", STYLE)?;
    write(
        folder,
        "surface/shared/size.ts",
        "export const sized = (size: number): string => `${size}px`\n",
    )?;
    write(folder, "surface/assets/fonts/hand.woff2", "font")
}
