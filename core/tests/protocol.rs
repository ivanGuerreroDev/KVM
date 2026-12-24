use sidehop_core::protocol::{DecodeError, MAX_CHUNK, MAX_SCREEN, Message};

fn samples() -> Vec<Message> {
    vec![
        Message::Hello { version: 1, width: 1512, height: 982 },
        Message::Enter { x: 0, y: 500 },
        Message::Leave,
        Message::MouseMove { x: 1511, y: -3 },
        Message::MouseButton { button: 2, pressed: true, clicks: 2 },
        Message::Scroll { dx: -10, dy: i32::MAX },
        Message::Key { code: 55, pressed: false },
        Message::ClipboardChunk { id: 7, total: 10, offset: 4, data: vec![1, 2, 3] },
        Message::Ping,
    ]
}

#[test]
fn every_message_survives_a_round_trip() {
    for message in samples() {
        assert_eq!(Message::decode(&message.encode()), Ok(message));
    }
}

#[test]
fn encoding_is_big_endian_and_stable() {
    let bytes = Message::Key { code: 0x0102, pressed: true }.encode();
    assert_eq!(bytes, [0x20, 0x01, 0x02, 0x01]);
}

#[test]
fn every_truncation_is_rejected() {
    for message in samples() {
        let bytes = message.encode();
        for end in 0..bytes.len() {
            let result = Message::decode(&bytes[..end]);
            // A shorter chunk is still a chunk: its data runs to the end of the frame.
            let is_shorter_chunk = matches!(result, Ok(Message::ClipboardChunk { .. }));
            assert!(result.is_err() || is_shorter_chunk, "{message:?} cut at {end}");
        }
    }
}

#[test]
fn trailing_bytes_are_rejected() {
    let mut bytes = Message::Ping.encode();
    bytes.push(0);
    assert_eq!(Message::decode(&bytes), Err(DecodeError::TrailingBytes));
}

#[test]
fn unknown_tags_and_bad_booleans_are_rejected() {
    assert_eq!(Message::decode(&[0xEE]), Err(DecodeError::UnknownTag(0xEE)));
    assert_eq!(Message::decode(&[0x20, 0, 1, 2]), Err(DecodeError::InvalidValue));
}

#[test]
fn screens_must_have_a_sane_size() {
    for (width, height) in [(0, 10), (10, 0), (MAX_SCREEN + 1, 10)] {
        let bytes = Message::Hello { version: 1, width, height }.encode();
        assert_eq!(Message::decode(&bytes), Err(DecodeError::InvalidValue));
    }
}

#[test]
fn an_oversized_chunk_is_rejected() {
    let data = vec![0; MAX_CHUNK + 1];
    let bytes = Message::ClipboardChunk { id: 1, total: 99_999, offset: 0, data }.encode();
    assert_eq!(Message::decode(&bytes), Err(DecodeError::InvalidValue));
}

#[test]
fn arbitrary_bytes_never_panic() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    for round in 0..200_000_usize {
        let bytes: Vec<u8> = (0..round % 24)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 32) as u8
            })
            .collect();
        if let Ok(message) = Message::decode(&bytes) {
            assert_eq!(message.encode(), bytes);
        }
    }
}
