use serde::{Deserialize, Serialize};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
pub struct Settings {
    pub work_minutes: f64,
    pub break_seconds: f64,
    pub tips: String,
    pub background_media_path: Option<String>,
    pub screen_scope: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            work_minutes: 20.,
            break_seconds: 20.,
            tips: "看看 20 英尺（约 6 米）外，放松眼睛。".into(),
            background_media_path: None,
            screen_scope: 0,
        }
    }
}

impl Settings {
    pub fn valid_seconds(value: f64) -> bool {
        Duration::try_from_secs_f64(value).is_ok_and(|v| !v.is_zero())
    }

    pub fn supports(path: &str) -> bool {
        Path::new(path)
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| {
                ["jpg", "jpeg", "png", "gif", "bmp"]
                    .iter()
                    .any(|s| ext.eq_ignore_ascii_case(s))
            })
    }

    fn path() -> io::Result<PathBuf> {
        let root = env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .ok_or_else(|| io::Error::other("找不到 LOCALAPPDATA"))?;
        Ok(PathBuf::from(root)
            .join("ProtectMyEyes")
            .join("settings.json"))
    }

    pub fn parse(json: &str) -> io::Result<Self> {
        let s: Self = serde_json::from_str(json.trim_start_matches('\u{feff}'))?;
        s.validate()?;
        Ok(s)
    }

    fn validate(&self) -> io::Result<()> {
        if !Self::valid_seconds(self.work_minutes * 60.)
            || !Self::valid_seconds(self.break_seconds)
            || self.screen_scope > 1
            || self.tips.contains('\0')
            || self
                .background_media_path
                .as_ref()
                .is_some_and(|p| p.contains('\0'))
        {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "护眼设置无效"));
        }
        Ok(())
    }

    pub fn load() -> io::Result<Self> {
        match fs::read_to_string(Self::path()?) {
            Ok(data) => Self::parse(&data),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        self.validate()?;
        let path = Self::path()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let bytes = serde_json::to_vec_pretty(self)?;
        if let Err(err) = fs::write(&temp, bytes).and_then(|_| fs::rename(&temp, path)) {
            let _ = fs::remove_file(&temp);
            return Err(err);
        }
        Ok(())
    }
}
