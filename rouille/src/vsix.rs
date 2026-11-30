//! Construit le paquet .vsix de l'extension VS Code (un zip « stocké », sans dépendance)
//! puis l'installe avec la commande `code`.

use crate::course::Course;
use crate::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *t = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

/// Écrit une archive zip sans compression.
pub fn zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let (time, date) = (0u16, (2024 - 1980) << 9 | 1 << 5 | 1);
    for (name, data) in entries {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let n = name.as_bytes();
        let size = data.len() as u32;
        // En-tête local
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // noms en UTF-8
        out.extend_from_slice(&0u16.to_le_bytes()); // stocké
        out.extend_from_slice(&time.to_le_bytes());
        out.extend_from_slice(&(date as u16).to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(n.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(n);
        out.extend_from_slice(data);
        // Répertoire central
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&time.to_le_bytes());
        central.extend_from_slice(&(date as u16).to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(n.len() as u16).to_le_bytes());
        // longueur extra (2), commentaire (2), disque (2), attributs internes (2) et externes (4)
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(n);
    }
    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with('.')
            || name == "node_modules"
            || name == "test"
            || name.ends_with(".vsix")
        {
            continue;
        }
        if p.is_dir() {
            walk(&p, base, out)?;
        } else {
            let rel = p
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push((format!("extension/{rel}"), std::fs::read(&p)?));
        }
    }
    Ok(())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn build(c: &Course) -> Result<PathBuf, String> {
    let ext = c.root.join("vscode-extension");
    let pkg = Json::parse(
        &std::fs::read_to_string(ext.join("package.json")).map_err(|e| e.to_string())?,
    )?;
    let name = pkg["name"].str_or("rouille-academy");
    let version = pkg["version"].str_or("0.1.0");
    let publisher = pkg["publisher"].str_or("rouille");
    let display = pkg["displayName"].str_or(name);
    let desc = pkg["description"].str_or("");
    let engine = pkg["engines"]["vscode"].str_or("^1.80.0");

    let mut entries = vec![];
    let manifest = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011" xmlns:d="http://schemas.microsoft.com/developer/vsx-schema-design/2011">
  <Metadata>
    <Identity Language="en-US" Id="{name}" Version="{version}" Publisher="{publisher}" />
    <DisplayName>{display}</DisplayName>
    <Description xml:space="preserve">{desc}</Description>
    <Categories>Education,Linters</Categories>
    <GalleryFlags>Public</GalleryFlags>
    <Properties>
      <Property Id="Microsoft.VisualStudio.Code.Engine" Value="{engine}" />
      <Property Id="Microsoft.VisualStudio.Code.ExtensionDependencies" Value="" />
      <Property Id="Microsoft.VisualStudio.Code.ExtensionPack" Value="" />
      <Property Id="Microsoft.VisualStudio.Code.ExtensionKind" Value="workspace" />
      <Property Id="Microsoft.VisualStudio.Code.LocalizedLanguages" Value="" />
    </Properties>
  </Metadata>
  <Installation>
    <InstallationTarget Id="Microsoft.VisualStudio.Code" />
  </Installation>
  <Dependencies />
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true" />
  </Assets>
</PackageManifest>
"#,
        name = xml_escape(name),
        version = xml_escape(version),
        publisher = xml_escape(publisher),
        display = xml_escape(display),
        desc = xml_escape(desc),
        engine = xml_escape(engine),
    );
    let types = r#"<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension=".json" ContentType="application/json" /><Default Extension=".js" ContentType="application/javascript" /><Default Extension=".vsixmanifest" ContentType="text/xml" /><Default Extension=".svg" ContentType="image/svg+xml" /><Default Extension=".png" ContentType="image/png" /><Default Extension=".md" ContentType="text/markdown" /><Default Extension=".txt" ContentType="text/plain" /></Types>
"#;
    entries.push(("extension.vsixmanifest".to_string(), manifest.into_bytes()));
    entries.push(("[Content_Types].xml".to_string(), types.as_bytes().to_vec()));
    walk(&ext, &ext, &mut entries).map_err(|e| e.to_string())?;

    let out_dir = c.root.join("target");
    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    let out = out_dir.join(format!("{name}-{version}.vsix"));
    std::fs::write(&out, zip(&entries)).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Installe le .vsix avec la CLI `code` (ou ses variantes). Retourne la commande utilisée.
pub fn install(vsix: &Path) -> Result<String, String> {
    let candidates = ["code", "code-insiders", "codium", "cursor"];
    for cli in candidates {
        #[cfg(windows)]
        let mut cmd = {
            let mut c = Command::new("cmd");
            c.args(["/C", cli]);
            c
        };
        #[cfg(not(windows))]
        let mut cmd = Command::new(cli);
        cmd.arg("--install-extension").arg(vsix).arg("--force");
        if let Ok(o) = cmd.output() {
            if o.status.success() {
                return Ok(cli.to_string());
            }
        }
    }
    Err("commande `code` introuvable".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crc_connu() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }
}
