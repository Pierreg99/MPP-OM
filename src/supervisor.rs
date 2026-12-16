//! Trusted local child only. Not a sandbox or process-tree supervisor.
use std::{ffi::OsString, io, path::Path, process::{Child, Command, ExitStatus, Stdio}};
#[derive(Default)]
pub struct Supervisor { child: Option<Child> }
impl Supervisor {
    pub fn start(&mut self, exe: &Path, args: &[OsString]) -> io::Result<u32> {
        if self.child.is_some() {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, "child already managed"));
        }
        if !exe.is_absolute() || args.len() > 64 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "absolute executable and at most 64 arguments required"));
        }
        let child = Command::new(exe).args(args).env_clear()
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
        let id = child.id();
        self.child = Some(child);
        Ok(id)
    }
    pub fn poll(&mut self) -> io::Result<Option<ExitStatus>> {
        let Some(child) = self.child.as_mut() else { return Ok(None); };
        let status = child.try_wait()?;
        if status.is_some() { self.child = None; }
        Ok(status)
    }
    pub fn stop(&mut self) -> io::Result<Option<ExitStatus>> {
        let Some(child) = self.child.as_mut() else { return Ok(None); };
        if let Some(status) = child.try_wait()? {
            self.child = None;
            return Ok(Some(status));
        }
        if let Err(e) = child.kill() {
            if let Some(status) = child.try_wait()? {
                self.child = None;
                return Ok(Some(status));
            }
            return Err(e);
        }
        let status = child.wait()?;
        self.child = None;
        Ok(Some(status))
    }
}
impl Drop for Supervisor {
    fn drop(&mut self) { let _ = self.stop(); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn relative_denied() {
        let mut s = Supervisor::default();
        assert_eq!(s.start(Path::new("program"), &[]).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert!(s.stop().unwrap().is_none());
    }
    #[test] fn direct_child() {
        let mut s = Supervisor::default();
        let exe = std::env::current_exe().unwrap();
        assert!(s.start(&exe, &["--list".into()]).unwrap() > 0);
        assert_eq!(s.start(&exe, &[]).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert!(s.stop().unwrap().is_some());
        assert!(s.stop().unwrap().is_none());
    }
}
