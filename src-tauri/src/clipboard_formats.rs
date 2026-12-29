use crate::{decode, encode, Result};
use image::{DynamicImage, ImageFormat, ImageReader};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Cursor;
use std::sync::LazyLock;
#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    pub kind: String,
    pub text: String,
    pub app: String,
    pub icon: String,
    pub time: u64,
    pub size: usize,
    pub tags: Vec<String>,
    pub folders: Vec<String>,
    pub favorite: bool,
    pub pinned: bool,
    pub uses: u32,
    pub html: String,
    pub rtf: String,
    pub thumb: String,
    pub dimensions: String,
    pub paths: Vec<String>,
}
impl Clip {
    pub fn identify(&mut self, picture: &[u8]) {
        if self.kind.is_empty() {
            self.kind = classify(&self.text).into()
        }
        let mut digest = Sha256::new();
        for bytes in [
            self.kind.as_bytes(),
            self.text.as_bytes(),
            self.html.as_bytes(),
            self.rtf.as_bytes(),
            picture,
        ] {
            digest.update((bytes.len() as u64).to_le_bytes());
            digest.update(bytes)
        }
        self.id = digest
            .finalize()
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect();
        self.size = self.text.len() + picture.len() + (self.html.len() + self.rtf.len()) * 3 / 4;
    }
    pub fn image(bytes: &[u8], dib: bool, limit: usize) -> Result<(Self, Vec<u8>)> {
        let mut bmp = Vec::new();
        let input = if dib {
            if bytes.len() < 40 {
                return Err("format".into());
            }
            let word = |i| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
            let depth = u16::from_le_bytes([bytes[14], bytes[15]]);
            let colors = if word(32) != 0 {
                word(32)
            } else if depth <= 8 {
                1u32 << depth
            } else {
                0
            };
            let offset = 14u64
                + word(0) as u64
                + 4 * colors as u64
                + if word(0) == 40 && word(16) == 3 {
                    12
                } else {
                    0
                };
            if offset >= bytes.len() as u64 + 14 {
                return Err("format".into());
            }
            bmp.extend(b"BM");
            bmp.extend(((bytes.len() + 14) as u32).to_le_bytes());
            bmp.extend([0; 4]);
            bmp.extend((offset as u32).to_le_bytes());
            bmp.extend(bytes);
            &bmp[..]
        } else {
            bytes
        };
        let reader = ImageReader::new(Cursor::new(input))
            .with_guessed_format()
            .map_err(|_| "format")?;
        let (w, h) = reader.into_dimensions().map_err(|_| "format")?;
        if w as u64 * h as u64 > 32_000_000 || w > 32768 || h > 32768 {
            return Err("size".into());
        }
        let img = image::load_from_memory(input).map_err(|_| "format")?;
        let png = if dib {
            serialize_image(&img, ImageFormat::Png)?
        } else {
            bytes.to_vec()
        };
        if png.len() > limit {
            return Err("size".into());
        }
        let thumb = serialize_image(&img.thumbnail(360, 240), ImageFormat::Png)?;
        let dimensions = format!("{w} × {h}");
        Ok((
            Self {
                kind: "image".into(),
                thumb: encode(&thumb),
                text: format!("PNG · {dimensions}"),
                dimensions,
                ..Default::default()
            },
            png,
        ))
    }
    pub fn rich(&self) -> Vec<Vec<u8>> {
        [&self.html, &self.rtf]
            .map(|s| decode(s).unwrap_or_default())
            .to_vec()
    }
}
pub fn serialize_image(img: &DynamicImage, f: ImageFormat) -> Result<Vec<u8>> {
    let mut data = Cursor::new(Vec::new());
    img.write_to(&mut data, f).map_err(|_| "format")?;
    Ok(data.into_inner())
}
static RULES: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| {
    [
 ("link",r"(?i)^https?://[^\s]+$"),
 ("color",r"(?i)^(#[0-9a-f]{3,4}|#[0-9a-f]{6}|#[0-9a-f]{8}|(?:rgb|hsl)a?\([\d\s.,%/+-]+\))$"),
 ("contact",r"(?i)^(?:[^\s@]+@[^\s@]+\.[^\s@]+|\+?\d[\d ()-]{6,20}\d)$"),
 ("file",r#"^(?:[a-zA-Z]:[\\/]|\\\\)[^\r\n"]+$"#),
 ("code",r"(?im)(^\s*(?:import |export |function |fn |def |class |const |let |var |select .+ from |#include |public |interface |use \w+::|<[a-z][^>]*>|[\[{]\s*[\x22\[{])|=>|\w+\(.*\);|^\s*[\[{]\s*[\]}])")
].map(|(k,r)|(k,Regex::new(r).unwrap())).into()
});
pub fn classify(s: &str) -> &'static str {
    RULES
        .iter()
        .find(|(_, r)| r.is_match(s.trim()))
        .map(|p| p.0)
        .unwrap_or("text")
}
