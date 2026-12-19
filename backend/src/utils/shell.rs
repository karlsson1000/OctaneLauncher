use std::path::PathBuf;

pub fn open_folder(path: PathBuf) -> Result<(), std::io::Error> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer.exe")
            .arg(&path)
            .spawn()
            .map(|_| ())
    }

    #[cfg(not(target_os = "windows"))]
    {
        open::that(path)
    }
}
