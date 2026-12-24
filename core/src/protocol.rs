//! The messages that two Macs exchange, and their encoding. `docs/PROTOCOL.md` specifies both.

/// Both sides must speak the same version.
pub const PROTOCOL_VERSION: u16 = 1;
/// The most clipboard bytes that one message carries.
pub const MAX_CHUNK: usize = 32 * 1024;
/// The widest or tallest screen that a peer may announce, in points.
pub const MAX_SCREEN: u32 = 65_535;

const TAG_HELLO: u8 = 0x01;
const TAG_ENTER: u8 = 0x02;
const TAG_LEAVE: u8 = 0x03;
const TAG_MOUSE_MOVE: u8 = 0x10;
const TAG_MOUSE_BUTTON: u8 = 0x11;
const TAG_SCROLL: u8 = 0x12;
const TAG_KEY: u8 = 0x20;
const TAG_CLIPBOARD_CHUNK: u8 = 0x30;
const TAG_PING: u8 = 0x40;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The first message from each side: its protocol version and its screen's size in points.
    Hello { version: u16, width: u32, height: u32 },
    /// The pointer enters the client's screen at this position.
    Enter { x: i32, y: i32 },
    /// The pointer went back to the server.
    Leave,
    /// The pointer's new absolute position on the client's screen.
    MouseMove { x: i32, y: i32 },
    /// `clicks` is 2 for a double click.
    MouseButton { button: u8, pressed: bool, clicks: u8 },
    /// In pixels.
    Scroll { dx: i32, dy: i32 },
    /// A macOS virtual key code.
    Key { code: u16, pressed: bool },
    /// Part of a UTF-8 text of `total` bytes.
    ClipboardChunk { id: u32, total: u32, offset: u32, data: Vec<u8> },
    /// Shows that the connection is alive.
    Ping,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The message ends too early.
    Truncated,
    /// The message has bytes after its last field.
    TrailingBytes,
    UnknownTag(u8),
    /// A field has a value that the protocol doesn't allow.
    InvalidValue,
}

impl Message {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Message::Hello { version, width, height } => {
                out.push(TAG_HELLO);
                out.extend_from_slice(&version.to_be_bytes());
                out.extend_from_slice(&width.to_be_bytes());
                out.extend_from_slice(&height.to_be_bytes());
            }
            Message::Enter { x, y } => put_pair(&mut out, TAG_ENTER, *x, *y),
            Message::Leave => out.push(TAG_LEAVE),
            Message::MouseMove { x, y } => put_pair(&mut out, TAG_MOUSE_MOVE, *x, *y),
            Message::MouseButton { button, pressed, clicks } => {
                out.push(TAG_MOUSE_BUTTON);
                out.push(*button);
                out.push(u8::from(*pressed));
                out.push(*clicks);
            }
            Message::Scroll { dx, dy } => put_pair(&mut out, TAG_SCROLL, *dx, *dy),
            Message::Key { code, pressed } => {
                out.push(TAG_KEY);
                out.extend_from_slice(&code.to_be_bytes());
                out.push(u8::from(*pressed));
            }
            Message::ClipboardChunk { id, total, offset, data } => {
                out.push(TAG_CLIPBOARD_CHUNK);
                out.extend_from_slice(&id.to_be_bytes());
                out.extend_from_slice(&total.to_be_bytes());
                out.extend_from_slice(&offset.to_be_bytes());
                out.extend_from_slice(data);
            }
            Message::Ping => out.push(TAG_PING),
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Message, DecodeError> {
        let mut reader = Reader { bytes, position: 0 };
        let message = match reader.u8()? {
            TAG_HELLO => {
                let version = reader.u16()?;
                let width = reader.u32()?;
                let height = reader.u32()?;
                if !is_screen_length(width) || !is_screen_length(height) {
                    return Err(DecodeError::InvalidValue);
                }
                Message::Hello { version, width, height }
            }
            TAG_ENTER => Message::Enter { x: reader.i32()?, y: reader.i32()? },
            TAG_LEAVE => Message::Leave,
            TAG_MOUSE_MOVE => Message::MouseMove { x: reader.i32()?, y: reader.i32()? },
            TAG_MOUSE_BUTTON => {
                Message::MouseButton { button: reader.u8()?, pressed: reader.bool()?, clicks: reader.u8()? }
            }
            TAG_SCROLL => Message::Scroll { dx: reader.i32()?, dy: reader.i32()? },
            TAG_KEY => Message::Key { code: reader.u16()?, pressed: reader.bool()? },
            TAG_CLIPBOARD_CHUNK => {
                let id = reader.u32()?;
                let total = reader.u32()?;
                let offset = reader.u32()?;
                let data = reader.rest();
                if data.len() > MAX_CHUNK {
                    return Err(DecodeError::InvalidValue);
                }
                Message::ClipboardChunk { id, total, offset, data }
            }
            TAG_PING => Message::Ping,
            tag => return Err(DecodeError::UnknownTag(tag)),
        };
        if reader.position < bytes.len() {
            return Err(DecodeError::TrailingBytes);
        }
        Ok(message)
    }
}

fn put_pair(out: &mut Vec<u8>, tag: u8, first: i32, second: i32) {
    out.push(tag);
    out.extend_from_slice(&first.to_be_bytes());
    out.extend_from_slice(&second.to_be_bytes());
}

fn is_screen_length(length: u32) -> bool {
    length > 0 && length <= MAX_SCREEN
}

struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl Reader<'_> {
    fn u8(&mut self) -> Result<u8, DecodeError> {
        match self.bytes.get(self.position) {
            Some(byte) => {
                self.position += 1;
                Ok(*byte)
            }
            None => Err(DecodeError::Truncated),
        }
    }

    fn u16(&mut self) -> Result<u16, DecodeError> {
        Ok(u16::from_be_bytes([self.u8()?, self.u8()?]))
    }

    fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_be_bytes([self.u8()?, self.u8()?, self.u8()?, self.u8()?]))
    }

    fn i32(&mut self) -> Result<i32, DecodeError> {
        Ok(i32::from_be_bytes([self.u8()?, self.u8()?, self.u8()?, self.u8()?]))
    }

    fn bool(&mut self) -> Result<bool, DecodeError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError::InvalidValue),
        }
    }

    fn rest(&mut self) -> Vec<u8> {
        let mut data = Vec::new();
        while let Some(byte) = self.bytes.get(self.position) {
            data.push(*byte);
            self.position += 1;
        }
        data
    }
}
