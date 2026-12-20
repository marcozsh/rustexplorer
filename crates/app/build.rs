use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RUSTEXPLORER_VERSION");

    #[cfg(target_os = "windows")]
    {
        use std::{env, fs};

        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let icon = manifest_dir.join("assets").join("app.ico");
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let rc_path = out_dir.join("app_icon.rc");

        let icon_path = icon.to_string_lossy().replace('\\', "\\\\");
        let version = env::var("RUSTEXPLORER_VERSION")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| {
                env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.9.0".to_string())
            });
        let numeric = version
            .split(['-', '+'])
            .next()
            .unwrap_or("1.9.0")
            .split('.')
            .filter_map(|part| part.parse::<u16>().ok())
            .collect::<Vec<_>>();
        let major = numeric.first().copied().unwrap_or(1);
        let minor = numeric.get(1).copied().unwrap_or(8);
        let patch = numeric.get(2).copied().unwrap_or(0);
        let rc = format!(
            "1 ICON \"{icon}\"\n\
             1 VERSIONINFO\n\
             FILEVERSION {major},{minor},{patch},0\n\
             PRODUCTVERSION {major},{minor},{patch},0\n\
             BEGIN\n\
               BLOCK \"StringFileInfo\"\n\
               BEGIN\n\
                 BLOCK \"040904b0\"\n\
                 BEGIN\n\
                   VALUE \"CompanyName\", \"RustExplorer\"\n\
                   VALUE \"FileDescription\", \"RustExplorer\"\n\
                   VALUE \"FileVersion\", \"{version}\"\n\
                   VALUE \"InternalName\", \"rustexplorer\"\n\
                   VALUE \"OriginalFilename\", \"rustexplorer.exe\"\n\
                   VALUE \"ProductName\", \"RustExplorer\"\n\
                   VALUE \"ProductVersion\", \"{version}\"\n\
                 END\n\
               END\n\
               BLOCK \"VarFileInfo\"\n\
               BEGIN\n\
                 VALUE \"Translation\", 0x409, 1200\n\
               END\n\
             END\n",
            icon = icon_path,
            version = version
        );
        fs::write(&rc_path, rc).unwrap();

        embed_resource::compile(&rc_path, embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
