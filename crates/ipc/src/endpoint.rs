//! 通信端点的平台差异。

use std::io;
use std::path::Path;

use interprocess::local_socket::tokio::Listener;
use interprocess::local_socket::{GenericFilePath, ListenerOptions, Name, ToFsName};

/// 端点名称就是数据目录中的套接字路径。
#[cfg(unix)]
pub(crate) fn name(path: &Path) -> io::Result<Name<'_>> {
    path.to_fs_name::<GenericFilePath>()
}

/// 命名管道不在文件系统中，用数据目录路径的摘要生成名称，使不同用户互不冲突。
#[cfg(windows)]
pub(crate) fn name(path: &Path) -> io::Result<Name<'static>> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    format!(r"\\.\pipe\codex-auto-continue-{:016x}", hasher.finish())
        .to_fs_name::<GenericFilePath>()
}

/// 数据目录的权限为 0700，已阻止其他用户访问；这里再把套接字本身限制为仅本人可用。
#[cfg(unix)]
pub(crate) fn listen(path: &Path) -> io::Result<Listener> {
    use std::fs::{Permissions, set_permissions};
    use std::os::unix::fs::PermissionsExt;
    // 上次异常退出可能留下套接字文件。调用者已持有单实例锁，可以安全覆盖。
    let listener = ListenerOptions::new().name(name(path)?).try_overwrite(true).create_tokio()?;
    set_permissions(path, Permissions::from_mode(0o600))?;
    Ok(listener)
}

/// 命名管道的默认权限允许其他用户读取，因此显式设为仅所有者可访问。
#[cfg(windows)]
pub(crate) fn listen(path: &Path) -> io::Result<Listener> {
    use interprocess::os::windows::local_socket::ListenerOptionsExt;
    use interprocess::os::windows::security_descriptor::SecurityDescriptor;
    use widestring::u16cstr;
    let descriptor = SecurityDescriptor::deserialize(u16cstr!("D:P(A;;GA;;;OW)"))?;
    ListenerOptions::new().name(name(path)?).security_descriptor(descriptor).create_tokio()
}
