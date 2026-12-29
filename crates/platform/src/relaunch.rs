//! 更新之后重新打开应用。

use std::io;

/// 安排在当前进程退出后重新打开应用。
///
/// 返回 `false` 表示不需要特殊处理，调用者应使用通常的重启方式。只有 macOS 需要：
/// 旧进程退出之前就打开新的，系统会认为同时运行着两个应用，在程序坞中多显示一个图标，
/// 而不是使用用户固定的那一个。
#[cfg(target_os = "macos")]
pub fn relaunch_after_exit() -> io::Result<bool> {
    let program = std::env::current_exe()?;
    let Some(bundle) = macos::bundle_of(&program) else { return Ok(false) };
    macos::open_after(std::process::id(), bundle, "/usr/bin/open")?;
    Ok(true)
}

#[cfg(not(target_os = "macos"))]
pub fn relaunch_after_exit() -> io::Result<bool> {
    Ok(false)
}

#[cfg(target_os = "macos")]
mod macos {
    use std::io;
    use std::os::unix::process::CommandExt;
    use std::path::Path;
    use std::process::{Command, Stdio};

    /// 等待进程退出，最多 30 秒，然后打开应用。
    ///
    /// 系统登记进程退出可能稍有延迟，此时打开会失败，因此再试几次。
    const SCRIPT: &str = r#"
n=0
while kill -0 "$1" 2>/dev/null && [ "$n" -lt 300 ]; do sleep 0.1; n=$((n + 1)); done
for _ in 1 2 3 4 5; do "$3" "$2" && exit 0; sleep 0.5; done
"#;

    /// 程序所在的应用包。直接运行未打包的程序时没有应用包。
    pub(super) fn bundle_of(program: &Path) -> Option<&Path> {
        let bundle = program.parent()?.parent()?.parent()?;
        (program.parent()?.ends_with("Contents/MacOS") && bundle.extension()? == "app")
            .then_some(bundle)
    }

    /// 参数单独传递而不拼接到脚本中，路径里的空格与引号不会被解释。
    pub(super) fn open_after(pid: u32, bundle: &Path, open: &str) -> io::Result<()> {
        Command::new("/bin/sh")
            .args(["-c", SCRIPT, "relaunch", &pid.to_string()])
            .arg(bundle)
            .arg(open)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            // 独立的进程组，不会随应用一起被终止。
            .process_group(0)
            .spawn()?;
        Ok(())
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::path::Path;
    use std::process::Command;
    use std::thread::sleep;
    use std::time::Duration;

    use super::macos::{bundle_of, open_after};

    #[test]
    fn only_packaged_programs_have_a_bundle() {
        let packaged = Path::new("/Applications/My App.app/Contents/MacOS/app");
        assert_eq!(bundle_of(packaged), Some(Path::new("/Applications/My App.app")));
        assert_eq!(bundle_of(Path::new("/work/target/debug/app")), None);
    }

    #[test]
    fn opens_only_after_the_process_has_exited() {
        let dir = tempfile::tempdir().unwrap();
        // 用 touch 代替 open，文件出现即表示已经执行。
        let opened = dir.path().join("it's opened");
        let mut running = Command::new("/bin/sleep").arg("30").spawn().unwrap();
        open_after(running.id(), &opened, "/usr/bin/touch").unwrap();
        sleep(Duration::from_millis(500));
        assert!(!opened.exists());

        running.kill().unwrap();
        running.wait().unwrap();
        let appeared = (0..50).any(|_| {
            sleep(Duration::from_millis(100));
            opened.exists()
        });
        assert!(appeared);
    }
}
