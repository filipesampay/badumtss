//! Cliente do MyInstants. Não existe API pública (o endpoint /api/v1 pede login),
//! então lemos o HTML das páginas de busca/índice, que é bem estável:
//!
//! <button class="small-button" onclick="play('/media/sounds/x.mp3', 'loader-123', 'slug')" ...>
//! <a href="/pt/instant/slug/" class="instant-link link-secondary">Título</a>

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};

pub const BASE: &str = "https://www.myinstants.com";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Instant {
    pub slug: String,
    pub title: String,
    /// Caminho relativo, ex.: /media/sounds/bruh.mp3
    pub mp3: String,
    /// Cor do botão no site (só estética).
    #[serde(default)]
    pub color: Option<[u8; 3]>,
}

fn client() -> &'static reqwest::blocking::Client {
    static C: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    C.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .user_agent("Mozilla/5.0 (SfxBoard desktop)")
            .timeout(Duration::from_secs(15))
            .build()
            .expect("http client")
    })
}

/// Busca. Query vazia = página "em alta no Brasil".
pub fn search(query: &str, page: u32) -> Result<Vec<Instant>> {
    let q = query.trim();
    let url = if q.is_empty() {
        reqwest::Url::parse_with_params(&format!("{BASE}/pt/index/br/"), &[("page", page.to_string())])?
    } else {
        reqwest::Url::parse_with_params(
            &format!("{BASE}/pt/search/"),
            &[("name", q.to_string()), ("page", page.to_string())],
        )?
    };
    let resp = client().get(url).send()?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(Vec::new()); // passou da última página
    }
    if !resp.status().is_success() {
        bail!("MyInstants respondeu {}", resp.status());
    }
    Ok(parse(&resp.text()?))
}

pub fn parse(html: &str) -> Vec<Instant> {
    static RE_PLAY: OnceLock<Regex> = OnceLock::new();
    static RE_TITLE: OnceLock<Regex> = OnceLock::new();
    static RE_COLOR: OnceLock<Regex> = OnceLock::new();
    let re_play = RE_PLAY.get_or_init(|| {
        Regex::new(r#"onclick="play\('([^']+)',\s*'[^']*',\s*'([^']+)'\)""#).unwrap()
    });
    let re_title =
        RE_TITLE.get_or_init(|| Regex::new(r#"class="instant-link[^"]*"[^>]*>([^<]+)</a>"#).unwrap());
    let re_color =
        RE_COLOR.get_or_init(|| Regex::new(r"background-color:\s*#([0-9a-fA-F]{6})").unwrap());

    let mut out = Vec::new();
    for chunk in html.split(r#"<div class="instant">"#).skip(1) {
        let Some(p) = re_play.captures(chunk) else { continue };
        let title = re_title
            .captures(chunk)
            .map(|c| unescape(c[1].trim()))
            .unwrap_or_else(|| p[2].to_string());
        let color = re_color.captures(chunk).and_then(|c| {
            let v = u32::from_str_radix(&c[1], 16).ok()?;
            Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
        });
        out.push(Instant { slug: p[2].to_string(), title, mp3: p[1].to_string(), color });
    }
    out
}

fn unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

/// Baixa o mp3 para o cache (se ainda não existir) e devolve o caminho local.
pub fn download(inst: &Instant, cache_dir: &Path) -> Result<PathBuf> {
    let safe: String = inst
        .slug
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let ext = Path::new(&inst.mp3).extension().and_then(|e| e.to_str()).unwrap_or("mp3");
    let path = cache_dir.join(format!("{safe}.{ext}"));
    if path.exists() {
        return Ok(path);
    }
    std::fs::create_dir_all(cache_dir)?;
    let url = if inst.mp3.starts_with("http") { inst.mp3.clone() } else { format!("{BASE}{}", inst.mp3) };
    let resp = client().get(&url).send().context("download do som")?;
    if !resp.status().is_success() {
        bail!("download falhou: {}", resp.status());
    }
    let bytes = resp.bytes()?;
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, &bytes)?;
    std::fs::rename(&tmp, &path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bate no site de verdade: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn live_search_and_download() {
        let r = search("bruh", 1).expect("busca");
        assert!(r.len() > 5, "poucos resultados: {}", r.len());
        let trending = search("", 1).expect("em alta");
        assert!(!trending.is_empty());
        let dir = std::env::temp_dir().join("sfx-board-test");
        let path = download(&r[0], &dir).expect("download");
        assert!(std::fs::metadata(&path).unwrap().len() > 1000);
        let snd = crate::audio::decode_file(&path).expect("decode");
        assert!(snd.rate > 8000 && snd.samples.len() > 1000);
        println!("{} resultados; '{}' decodificado: {} amostras @ {} Hz", r.len(), r[0].title, snd.samples.len(), snd.rate);
    }

    #[test]
    fn parses_instant_block() {
        let html = r#"<div class="instant">
<div class="circle small-button-background" style="background-color:#ffff33;"></div>
<button class="small-button" onclick="play('/media/sounds/movie_1.mp3', 'loader-23010', 'bruh')" title="Tocar o som de BRUH" type="button"></button>
<a href="/pt/instant/bruh/" class="instant-link link-secondary">BRUH &amp; cia</a>
</div>"#;
        let v = parse(html);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].slug, "bruh");
        assert_eq!(v[0].mp3, "/media/sounds/movie_1.mp3");
        assert_eq!(v[0].title, "BRUH & cia");
        assert_eq!(v[0].color, Some([0xff, 0xff, 0x33]));
    }
}
