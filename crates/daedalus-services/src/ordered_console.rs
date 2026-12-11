//! One clock for everything a Run console shows.
//!
//! stdout and stderr are read by two threads and typed input is written
//! from a third; each chunk takes a sequence number from one shared counter
//! *at the moment it is read (or written)* and is queued under the same lock,
//! so the queue order is the sequence order. The console renders in that
//! order, which keeps interleaved output and input chronological (a stderr
//! line printed between two stdout lines shows between them).

use std::sync::mpsc::{Receiver, SendError, Sender};
use std::sync::{Arc, Mutex};

/// An item with its place in the run's sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seq<T> {
    pub seq: u64,
    pub item: T,
}

/// Sending half: numbers and queues an item atomically. Clone it for each
/// reader thread.
pub struct SeqSender<T> {
    inner: Arc<Mutex<(u64, Sender<Seq<T>>)>>,
}

impl<T> Clone for SeqSender<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<T> SeqSender<T> {
    /// Returns the item's sequence number.
    pub fn send(&self, item: T) -> Result<u64, SendError<T>> {
        let mut guard = match self.inner.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let seq = guard.0 + 1;
        match guard.1.send(Seq { seq, item }) {
            Ok(()) => {
                guard.0 = seq;
                Ok(seq)
            }
            Err(SendError(s)) => Err(SendError(s.item)),
        }
    }
}

/// A sequenced channel: items arrive in sequence order.
pub fn channel<T>() -> (SeqSender<T>, Receiver<Seq<T>>) {
    let (tx, rx) = std::sync::mpsc::channel();
    (
        SeqSender {
            inner: Arc::new(Mutex::new((0, tx))),
        },
        rx,
    )
}

/// Checks arrival order on the receiving side.
#[derive(Clone, Copy, Debug, Default)]
pub struct OrderCheck {
    last: u64,
}

impl OrderCheck {
    /// The item's payload; `false` in the flag when it arrived out of order
    /// (never, by construction; kept as a guard for future senders).
    pub fn accept<T>(&mut self, s: Seq<T>) -> (T, bool) {
        let in_order = s.seq > self.last;
        self.last = self.last.max(s.seq);
        (s.item, in_order)
    }
}

/// Sort a batch by sequence number (for merging separately queued items).
pub fn in_order<T>(mut items: Vec<Seq<T>>) -> Vec<T> {
    items.sort_by_key(|s| s.seq);
    items.into_iter().map(|s| s.item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_senders_arrive_in_sequence_order() {
        let (tx, rx) = channel::<(u8, u32)>();
        let threads: Vec<_> = (0..4u8)
            .map(|t| {
                let tx = tx.clone();
                std::thread::spawn(move || {
                    for i in 0..500 {
                        tx.send((t, i)).unwrap();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        drop(tx);
        let mut check = OrderCheck::default();
        let mut per_thread = [0u32; 4];
        let mut n = 0;
        for s in rx {
            assert_eq!(s.seq, n + 1);
            n = s.seq;
            let ((t, i), ok) = check.accept(s);
            assert!(ok);
            assert_eq!(
                per_thread[t as usize], i,
                "each thread's items stay in order"
            );
            per_thread[t as usize] += 1;
        }
        assert_eq!(n, 2000);
    }

    #[test]
    fn in_order_sorts_by_sequence() {
        let v = vec![
            Seq { seq: 3, item: 'c' },
            Seq { seq: 1, item: 'a' },
            Seq { seq: 2, item: 'b' },
        ];
        assert_eq!(in_order(v), ['a', 'b', 'c']);
    }
}
