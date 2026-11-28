//! Moves a session's output to the webview: in order and byte for byte, with the chunks already waiting joined into
//! one message.
//!
//! The bytes are never decoded here. A chunk may end inside a UTF-8 character or an escape sequence, and xterm.js
//! reassembles both across messages, so decoding a chunk on its own would corrupt the character at the cut.

use std::sync::mpsc::Receiver;

/// The size at which a message stops taking more waiting chunks. xterm.js parses one message at a time, so a flood
/// of output still renders in steps instead of freezing the window.
pub const MAX_MESSAGE: usize = 64 * 1024;

/// Reads `output` until it ends, passing each message to `send`; stops early when `send` returns `false` (the
/// webview has gone).
pub fn forward(output: &Receiver<Vec<u8>>, mut send: impl FnMut(Vec<u8>) -> bool) {
    while let Ok(mut message) = output.recv() {
        while message.len() < MAX_MESSAGE {
            match output.try_recv() {
                Ok(more) => message.extend_from_slice(&more),
                Err(_) => break,
            }
        }
        if !send(message) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    /// Long enough for a slow CI runner; a pass never waits this long.
    const DEADLINE: Duration = Duration::from_secs(30);

    /// Forwards everything already sent on a closed stream and returns the messages.
    fn forward_all(chunks: &[&[u8]]) -> Vec<Vec<u8>> {
        let (sender, output) = mpsc::channel();
        for chunk in chunks {
            sender.send(chunk.to_vec()).expect("the stream is open");
        }
        drop(sender);
        let mut messages = Vec::new();
        forward(&output, |message| {
            messages.push(message);
            true
        });
        messages
    }

    #[test]
    fn characters_and_escape_sequences_cut_across_messages_arrive_intact() {
        // "€" is E2 82 AC; the cuts fall inside it and inside the color sequence ESC [ 3 1 m.
        let chunks: [&[u8]; 3] = [b"price \xe2\x82", b"\xac \x1b[3", b"1mred\x1b[0m"];
        let (sender, output) = mpsc::channel();
        let (deliver, delivered) = mpsc::channel();
        let forwarder = thread::spawn(move || {
            forward(&output, |message| deliver.send(message).is_ok());
        });
        // Each chunk is sent only after the one before it was delivered, so each travels as its own message and
        // the cuts survive to the webview.
        let mut messages = Vec::new();
        for chunk in chunks {
            sender.send(chunk.to_vec()).expect("the stream is open");
            messages.push(
                delivered
                    .recv_timeout(DEADLINE)
                    .expect("the chunk is delivered"),
            );
        }
        drop(sender);
        forwarder.join().expect("forwarding ends with the stream");
        assert_eq!(messages, chunks.map(<[u8]>::to_vec));
    }

    #[test]
    fn output_arrives_in_order() {
        let (sender, output) = mpsc::channel();
        let expected: Vec<u8> = (0..20_000u32)
            .flat_map(|n| format!("{n};").into_bytes())
            .collect();
        let writer = thread::spawn(move || {
            for n in 0..20_000u32 {
                sender
                    .send(format!("{n};").into_bytes())
                    .expect("the stream is open");
            }
        });
        let mut received = Vec::new();
        forward(&output, |message| {
            received.extend_from_slice(&message);
            true
        });
        writer.join().expect("the writer finishes");
        assert_eq!(received, expected);
    }

    #[test]
    fn a_flood_is_sent_in_bounded_messages() {
        let chunk = [b'x'; 8192];
        let chunks: Vec<&[u8]> = (0..64).map(|_| &chunk[..]).collect();
        let messages = forward_all(&chunks);
        assert!(messages.len() > 1, "512 KiB is split, not one message");
        for message in &messages {
            assert!(
                message.len() < MAX_MESSAGE + chunk.len(),
                "a message of {} bytes",
                message.len()
            );
        }
        assert_eq!(messages.concat().len(), 64 * 8192);
    }

    #[test]
    fn forwarding_stops_when_the_webview_is_gone() {
        let (sender, output) = mpsc::channel();
        sender.send(b"first".to_vec()).expect("the stream is open");
        let (done, finished) = mpsc::channel();
        thread::spawn(move || {
            let mut sends = 0;
            forward(&output, |_| {
                sends += 1;
                false
            });
            let _ = done.send(sends);
        });
        // The stream stays open, so only `send`'s answer can end the forwarding.
        let sends = finished
            .recv_timeout(DEADLINE)
            .expect("forwarding stops within the deadline");
        assert_eq!(sends, 1);
        drop(sender);
    }
}
