// Native Jizura playback. Only the static glyph mask is uploaded per cue.
// Numeric effect IDs are shared with native_text in shaders.wgsl.
use serde_json::Value;
use std::{fs, path::Path};

#[derive(Debug)]
pub struct Cue {
    pub start: f64,
    pub end: f64,
    pub room: usize,
    pub text: String,
    pub effect: u8,
}

#[derive(Debug)]
pub struct Director {
    pub cues: Vec<Cue>,
    pub accent: [f32; 3],
    pub chroma: f32,
    pub motion: f32,
    pub bloom: f32,
    pub impact: bool,
    pub wide: bool,
}

fn effect(group: &str, key: &str) -> Option<u8> {
    Some(match (group, key) {
        ("enter", "assemble") => 1,
        ("hold", "shimmer") => 2,
        ("exit", "splitApart") => 3,
        ("treat", "glow") => 4,
        ("hold", "wave") => 5,
        ("enter", "slice") => 6,
        ("hold", "pulse") => 7,
        ("exit", "dissolve") => 8,
        ("enter", "splitJoin") => 9,
        ("hold", "breathe") => 10,
        ("exit", "slice") => 11,
        ("hold", "still") => 12,
        ("fx", "chroma") => 13,
        ("cam", "push") => 14,
        ("cam", "orbitDrift") => 15,
        _ => return None,
    })
}

impl Director {
    pub fn read(chart: &Path) -> Result<Self, String> {
        let mut paths = vec![chart.with_extension("jizura.json")];
        if let Some(root) = chart.parent().and_then(Path::parent) {
            paths.push(root.join("default.jizura.json"));
        }
        if let Some(root) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_owned)) {
            paths.push(root.join("jizura.jizura.json"));
        }
        let read = |path: &Path| -> Result<Value, String> {
            let buf = fs::read(path).map_err(|e| e.to_string())?;
            serde_json::from_slice(buf.strip_prefix(&[239,187,191]).unwrap_or(&buf))
                .map_err(|e| format!("{}: {e}", path.display()))
        };
        let preset = match paths.iter().find(|p| p.is_file()) {
            Some(p) => read(p)?,
            None => Value::Null,
        };
        Self::parse(&read(chart)?, &preset)
    }

    fn parse(doc: &Value, preset: &Value) -> Result<Self, String> {
        let mut cues = Vec::new();
        let mut last = 0.0;
        let list = doc["techniques"].as_array().ok_or("No techniques")?;
        if list.is_empty() { return Err("Empty timeline".into()); }
        for a in list {
            let g = a["g"].as_str().unwrap_or("");
            let k = a["k"].as_str().unwrap_or("");
            let id = effect(g, k).ok_or_else(|| format!("Unsupported cue {g}/{k}"))?;
            let start = a["t"].as_f64().ok_or("Missing time")?;
            let end = start + a["d"].as_f64().ok_or("Missing duration")?;
            let room = a["room"].as_u64().ok_or("Missing room")?;
            let text = a["text"].as_str().unwrap_or("").trim();
            if start < 0.0 || start < last - 1e-6 || end <= start || !end.is_finite()
                || room > 3 || text.is_empty() || text.chars().count() > 256 {
                return Err(format!("Invalid cue {}", cues.len()));
            }
            cues.push(Cue { start, end, room: room as usize, text: text.to_owned(), effect: id });
            last = end;
        }
        let rgb = preset["colors"]["accent"].as_str()
            .and_then(|s| s.strip_prefix('#')).filter(|s| s.len()==6)
            .and_then(|s| u32::from_str_radix(s,16).ok()).unwrap_or(0x00d5ff);
        let fx = &preset["fx"];
        Ok(Self {
            cues,
            accent: [16u32,8,0].map(|n| ((rgb >> n)&255) as f32 / 255.0),
            chroma: fx["chroma"].as_f64().unwrap_or(2.).clamp(0.,5.) as f32,
            motion: fx["motion"].as_f64().unwrap_or(1.).clamp(0.,2.) as f32,
            bloom: (preset["trigger"]["bloomIntensity"].as_f64().unwrap_or(65.) / 100.).clamp(0.,1.) as f32,
            impact: preset["amvCamera"]["beatImpact"].as_bool().unwrap_or(true),
            wide: preset["aspect"] == "21:9",
        })
    }

    pub fn at(&self, t: f64, room: usize) -> Option<(usize, &Cue)> {
        let i = self.cues.partition_point(|c| c.end <= t);
        self.cues.get(i).filter(|c| c.start <= t && c.room == room).map(|c| (i,c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn timeline() {
        let mut d=json!({"techniques":[
            {"g":"hold","k":"wave","room":1,"t":1,"d":1,"text":"A"},
            {"g":"exit","k":"slice","room":1,"t":2,"d":1,"text":"B"}]});
        let p=json!({"colors":{"accent":"#ff0080"},"fx":{"motion":999}});
        let a=Director::parse(&d,&p).unwrap();
        assert_eq!(a.motion,2.);
        assert_eq!(a.accent[0],1.);
        assert!(a.at(0.9,1).is_none() && a.at(1.,0).is_none() && a.at(3.,1).is_none());
        assert_eq!(a.at(2.,1).unwrap().1.text,"B");
        assert_eq!(a.at(1.1,1).unwrap().1.effect,5);
        d["techniques"][1]["t"]=json!(1.5);
        assert!(Director::parse(&d,&p).is_err());
    }
    #[test]
    fn validate_wgsl() {
        let module=naga::front::wgsl::parse_str(include_str!("shaders.wgsl")).unwrap();
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(),naga::valid::Capabilities::all())
            .validate(&module).unwrap();
    }
}
