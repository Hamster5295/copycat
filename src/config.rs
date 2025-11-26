use std::sync::{Arc, OnceLock};

use anyhow::Result;
use kovi::{
    RuntimeBot,
    log::{info, warn},
    tokio::fs,
};
use serde::Deserialize;

const DEFAULT_CONFIG: &str = r#"
# 复读阈值
repeat_after = 2
# 允许的群组白名单，注释掉则允许所有群
# allow_groups = [123456789]
"#;

pub(crate) static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Deserialize)]
struct ConfigFile {
    repeat_after: Option<u32>,
    allow_groups: Option<Vec<i64>>,
}

pub(crate) struct Config {
    pub(crate) repeat_after: u32,
    pub(crate) allow_groups: Option<Vec<i64>>,
}

pub(crate) async fn init(bot: &Arc<RuntimeBot>) -> Result<&Config> {
    let config_path = bot.get_data_path().join("config.toml");

    // 修改读取逻辑：如果文件不存在，先创建目录和文件，再返回默认内容
    let config_txt = if !config_path.exists() {
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent).await?;
        }
        fs::write(&config_path, DEFAULT_CONFIG).await?;
        info!(
            "[copycat] Created default config file at {}",
            config_path.display()
        );
        DEFAULT_CONFIG.to_string()
    } else {
        match fs::read_to_string(&config_path).await {
            Ok(txt) => txt,
            Err(e) => {
                warn!("[copycat] Failed to read config file: {e}");
                return Err(e.into());
            }
        }
    };

    let config: ConfigFile = toml::from_str(&config_txt)?;
    Ok(CONFIG.get_or_init(|| Config {
        repeat_after: config.repeat_after.unwrap_or(2),
        allow_groups: config.allow_groups,
    }))
}
