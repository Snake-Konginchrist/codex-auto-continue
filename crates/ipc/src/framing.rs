//! 按行分帧的 JSON 消息读写。

use std::io::{self, ErrorKind};

use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// 单条消息的大小上限，防止异常的对端耗尽内存。
///
/// 列表包含全部会话，一万个会话大约需要 4 MiB，因此留有充足的余量。
const MAX_MESSAGE_BYTES: u64 = 32 * 1024 * 1024;

/// 读取一条消息。对端正常关闭连接时返回 `None`。
pub(crate) async fn read<T: DeserializeOwned>(
    reader: &mut (impl AsyncBufRead + Unpin),
) -> io::Result<Option<T>> {
    let mut line = Vec::new();
    let count = reader.take(MAX_MESSAGE_BYTES).read_until(b'\n', &mut line).await?;
    if count == 0 {
        return Ok(None);
    }
    if line.last() != Some(&b'\n') {
        return Err(io::Error::new(ErrorKind::InvalidData, "message is truncated or too large"));
    }
    Ok(Some(serde_json::from_slice(&line)?))
}

pub(crate) async fn write(
    writer: &mut (impl AsyncWrite + Unpin),
    message: &impl Serialize,
) -> io::Result<()> {
    let mut line = serde_json::to_vec(message)?;
    line.push(b'\n');
    writer.write_all(&line).await?;
    writer.flush().await
}
