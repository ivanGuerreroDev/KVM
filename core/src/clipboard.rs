//! Splits a clipboard text into messages, and puts one back together from an untrusted peer.

use crate::protocol::{MAX_CHUNK, Message};

/// The longest text that is shared, in bytes.
pub const MAX_CLIPBOARD: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardError {
    /// The text or a chunk is empty or too long.
    InvalidSize,
    /// A chunk doesn't continue the current transfer.
    OutOfOrder,
}

/// Splits a text into chunks that share the transfer's `id`.
pub fn split(id: u32, content: &[u8]) -> Result<Vec<Message>, ClipboardError> {
    if content.is_empty() || content.len() > MAX_CLIPBOARD {
        return Err(ClipboardError::InvalidSize);
    }
    let total = content.len() as u32;
    let mut messages = Vec::new();
    let mut offset = 0_u32;
    for part in content.chunks(MAX_CHUNK) {
        messages.push(Message::ClipboardChunk { id, total, offset, data: part.to_vec() });
        offset += part.len() as u32;
    }
    Ok(messages)
}

/// Receives one transfer at a time. A chunk at offset 0 starts a new one.
#[derive(Debug, Clone, Default)]
pub struct Assembler {
    id: u32,
    total: usize,
    received: Vec<u8>,
}

impl Assembler {
    /// Returns the whole text with the chunk that completes it.
    pub fn accept(
        self,
        id: u32,
        total: u32,
        offset: u32,
        data: &[u8],
    ) -> Result<(Assembler, Option<Vec<u8>>), ClipboardError> {
        let total = total as usize;
        if data.is_empty() || total > MAX_CLIPBOARD {
            return Err(ClipboardError::InvalidSize);
        }
        let current = if offset == 0 { Assembler { id, total, received: Vec::new() } } else { self };
        if current.id != id || current.total != total || current.received.len() != offset as usize {
            return Err(ClipboardError::OutOfOrder);
        }
        let mut received = current.received;
        if data.len() > total - received.len() {
            return Err(ClipboardError::InvalidSize);
        }
        received.extend_from_slice(data);
        if received.len() == total {
            return Ok((Assembler::default(), Some(received)));
        }
        Ok((Assembler { id, total, received }, None))
    }
}
