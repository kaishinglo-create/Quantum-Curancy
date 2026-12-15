//! Experimental wallet CLI. Trusted private directory, single operator.
#[cfg(unix)]
mod cli {
    use qcy_core::quantum::Wallet;
    use std::{fs::{self, File, OpenOptions}, io::{self, Read, Write}, os::unix::fs::{OpenOptionsExt, PermissionsExt}, path::Path};
    use zeroize::Zeroizing;
    fn err(message: &str) -> io::Error { io::Error::other(message) }
    fn password(prompt: &str) -> io::Result<Zeroizing<String>> {
        Ok(Zeroizing::new(rpassword::prompt_password(prompt)?))
    }
    fn new_password() -> io::Result<Zeroizing<String>> {
        let p = password("New passphrase: ")?;
        let q = password("Repeat passphrase: ")?;
        if *p != *q { return Err(err("Passphrases differ")); }
        Ok(p)
    }
    fn parent(path: &Path) -> &Path {
        path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))
    }
    fn check_dir(path: &Path) -> io::Result<()> {
        let m = fs::metadata(parent(path))?;
        if !m.is_dir() || m.permissions().mode() & 0o077 != 0 { return Err(err("Use a private directory (chmod 700)")); }
        Ok(())
    }
    fn read(path: &Path) -> io::Result<Vec<u8>> {
        check_dir(path)?;
        let m = fs::symlink_metadata(path)?;
        if !m.is_file() || m.permissions().mode() & 0o077 != 0 { return Err(err("Expected private regular wallet file")); }
        let mut bytes = Vec::new();
        File::open(path)?.take(97).read_to_end(&mut bytes)?;
        if bytes.len() != 96 { return Err(err("Invalid wallet length")); }
        Ok(bytes)
    }
    fn save_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
        check_dir(path)?;
        let mut random = [0u8;16];
        getrandom::fill(&mut random).map_err(|_| err("Random source failed"))?;
        let temp = parent(path).join(format!(".qcy-{}.tmp", hex(&random)));
        let mut f = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&temp)?;
        let result = (|| {
            f.write_all(bytes)?;
            f.sync_all()?;
            drop(f);
            fs::hard_link(&temp,path)?;
            File::open(parent(path))?.sync_all()
        })();
        let cleanup = fs::remove_file(&temp);
        result?;
        cleanup?;
        Ok(())
    }
    fn hex(bytes: &[u8]) -> String {
        use std::fmt::Write as _;
        let mut s = String::new();
        for b in bytes { write!(&mut s,"{b:02x}").expect("String write"); }
        s
    }
    fn unlock(path: &Path) -> io::Result<Wallet> {
        let bytes = read(path)?;
        let p = password("Wallet passphrase: ")?;
        Wallet::recover_backup(&bytes,p.as_bytes()).map_err(|_| err("Wallet unlock failed"))
    }
    fn export(w: &Wallet, path: &Path, p: &[u8]) -> io::Result<()> {
        let bytes = w.encrypted_backup(p).map_err(|_| err("Wallet encryption failed"))?;
        save_new(path,&bytes)
    }
    pub fn run() -> io::Result<()> {
        let a: Vec<_> = std::env::args_os().skip(1).collect();
        match a.as_slice() {
            [group,cmd,path] if group == "wallet" && cmd == "create" => {
                let w = Wallet::generate();
                export(&w,Path::new(path),new_password()?.as_bytes())?;
                println!("{}",hex(&w.address()));
            }
            [group,cmd,path] if group == "wallet" && (cmd == "address" || cmd == "verify") => {
                println!("{}",hex(&unlock(Path::new(path))?.address()));
            }
            [group,cmd,source,dest] if group == "wallet" && (cmd == "backup" || cmd == "restore" || cmd == "passwd") => {
                let w = unlock(Path::new(source))?;
                export(&w,Path::new(dest),new_password()?.as_bytes())?;
                println!("Encrypted copy created. Source unchanged. Verify before retiring old copies.");
            }
            _ => return Err(err("Usage: qcy wallet create|address|verify FILE; qcy wallet backup|restore|passwd SOURCE DEST")),
        }
        Ok(())
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn private_file_no_overwrite() {
            let mut r = [0u8;16];
            getrandom::fill(&mut r).unwrap();
            let dir = std::env::temp_dir().join(hex(&r));
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
            let p = dir.join("wallet");
            save_new(&p,&[1;96]).unwrap();
            assert_eq!(read(&p).unwrap(),vec![1;96]);
            assert_eq!(fs::metadata(&p).unwrap().permissions().mode() & 0o777,0o600);
            assert!(save_new(&p,&[2;96]).is_err());
            assert_eq!(read(&p).unwrap(),vec![1;96]);
            fs::remove_dir_all(dir).unwrap();
        }
    }
}
#[cfg(unix)]
fn main() -> std::process::ExitCode {
    match cli::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); std::process::ExitCode::FAILURE }
    }
}
#[cfg(not(unix))]
fn main() -> std::process::ExitCode {
    eprintln!("Wallet CLI currently requires Unix");
    std::process::ExitCode::FAILURE
}
