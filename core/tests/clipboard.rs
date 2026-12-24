use sidehop_core::clipboard::{Assembler, ClipboardError, MAX_CLIPBOARD, split};
use sidehop_core::protocol::{MAX_CHUNK, Message};

fn assemble(messages: Vec<Message>) -> Result<Option<Vec<u8>>, ClipboardError> {
    let mut assembler = Assembler::default();
    let mut finished = None;
    for message in messages {
        let Message::ClipboardChunk { id, total, offset, data } = message else { panic!() };
        let (next, done) = assembler.accept(id, total, offset, &data)?;
        assembler = next;
        finished = done.or(finished);
    }
    Ok(finished)
}

#[test]
fn text_of_any_size_survives_splitting() {
    for size in [1, MAX_CHUNK - 1, MAX_CHUNK, MAX_CHUNK + 1, 3 * MAX_CHUNK, MAX_CLIPBOARD] {
        let content: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
        let messages = split(1, &content).unwrap();
        assert!(messages.iter().all(|m| Message::decode(&m.encode()).as_ref() == Ok(m)));
        assert_eq!(assemble(messages), Ok(Some(content)));
    }
}

#[test]
fn empty_and_oversized_contents_are_refused() {
    assert_eq!(split(1, &[]), Err(ClipboardError::InvalidSize));
    assert_eq!(split(1, &vec![0; MAX_CLIPBOARD + 1]), Err(ClipboardError::InvalidSize));
}

#[test]
fn a_peer_cannot_announce_a_huge_transfer() {
    let result = Assembler::default().accept(1, u32::MAX, 0, &[1]);
    assert_eq!(result.err(), Some(ClipboardError::InvalidSize));
}

#[test]
fn gaps_and_overruns_are_refused() {
    let (started, _) = Assembler::default().accept(1, 4, 0, &[1, 2]).unwrap();
    assert_eq!(started.accept(1, 4, 3, &[4]).err(), Some(ClipboardError::OutOfOrder));
    let (started, _) = Assembler::default().accept(1, 4, 0, &[1, 2]).unwrap();
    assert_eq!(started.accept(1, 4, 2, &[3, 4, 5]).err(), Some(ClipboardError::InvalidSize));
    assert_eq!(Assembler::default().accept(1, 4, 0, &[]).err(), Some(ClipboardError::InvalidSize));
}

#[test]
fn a_newer_transfer_replaces_an_unfinished_one() {
    let (started, _) = Assembler::default().accept(1, 4, 0, &[1, 2]).unwrap();
    let (_, done) = started.accept(2, 2, 0, &[8, 9]).unwrap();
    assert_eq!(done, Some(vec![8, 9]));
}
