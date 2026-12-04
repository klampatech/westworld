//! Prediction and reconciliation (D30).
//!
//! The client sends ordered inputs and predicts locally with the *same*
//! `westworld-sim` code the server runs. When the server's answer arrives it
//! carries **the number of the last input the server consumed**, so the
//! comparison is like-for-like: the server's answer for input *n* against the
//! client's own answer for input *n*. Comparing with the client's *current*
//! position compares two different moments and looks like a disagreement when
//! there is none — the client is always a little ahead, and that is the
//! prediction doing its job.
//!
//! Three defects a first version had are rules with tests here:
//!
//! - the record of the client's own answers was not updated when a correction
//!   replayed the inputs, so the reported error never came back down;
//! - a request that failed on the way out dropped its inputs, which left the
//!   two simulations permanently apart;
//! - the server took the same input twice (fixed on the server's side).

use std::collections::VecDeque;

use westworld_sim::{PlayerInput, PlayerState};

/// One input the client produced, with the state it predicted for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sent {
    pub seq: u64,
    pub input: PlayerInput,
    /// What the client's own simulation said after applying it.
    pub state: PlayerState,
}

/// The server's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer {
    /// The number of the last input the server consumed.
    pub seq: Option<u64>,
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub grounded: bool,
}

/// The prediction: the inputs in flight, and what to do with an answer.
#[derive(Default)]
pub struct Predictor {
    sent: VecDeque<Sent>,
    next_seq: u64,
    /// Whether a correction is applied at all. `?reconcile=0` turns it off,
    /// which is the negative control: the same server publishing the same lie
    /// must then leave the client where it is.
    pub reconcile: bool,
    /// The distance between the server's answer and the client's own answer
    /// **for the same input**, in blocks.
    pub error: f32,
    /// The last input number the server acknowledged.
    pub acked: Option<u64>,
    /// How far the camera is being eased from where the body was, in blocks.
    pub ease: [f32; 3],
    /// How many corrections have been applied.
    pub corrections: usize,
}

impl Predictor {
    pub fn new() -> Self {
        Self {
            sent: VecDeque::new(),
            next_seq: 1,
            reconcile: true,
            error: 0.0,
            acked: None,
            ease: [0.0; 3],
            corrections: 0,
        }
    }

    /// Record one input and the state the client's simulation produced.
    pub fn record(&mut self, input: PlayerInput, state: PlayerState) -> u64 {
        let seq = self.next_seq;
        self.next_seq += 1;
        self.sent.push_back(Sent { seq, input, state });
        seq
    }

    /// The inputs the server has not acknowledged yet.
    pub fn pending(&self) -> Vec<Sent> {
        self.sent.iter().copied().collect()
    }

    pub fn pending_len(&self) -> usize {
        self.sent.len()
    }

    /// A request failed on the way out: its inputs go back, so the two
    /// simulations are not left permanently apart.
    pub fn requeue(&mut self, inputs: &[Sent]) {
        for input in inputs.iter().rev() {
            if !self.sent.iter().any(|s| s.seq == input.seq) {
                self.sent.push_front(*input);
            }
        }
    }

    /// The client's own answer for an input, if it still has it.
    pub fn own_answer(&self, seq: u64) -> Option<PlayerState> {
        self.sent.iter().find(|s| s.seq == seq).map(|s| s.state)
    }

    /// A replay produced a new answer for an input that is still in flight.
    /// The record has to be updated: comparing the server's next answer with
    /// the answer the client had *before* the correction measures a
    /// difference the correction has already removed, so the error never
    /// comes back down and the client corrects itself for ever.
    pub fn rerecord(&mut self, seq: u64, state: PlayerState) {
        if let Some(sent) = self.sent.iter_mut().find(|s| s.seq == seq) {
            sent.state = state;
        }
    }

    /// What to do with the server's answer. Returns the state the body should
    /// be put at and the inputs to replay, or `None` when the answer is not
    /// used (reconciliation off, or an input the client does not have).
    pub fn plan(&mut self, answer: &Answer) -> Option<Plan> {
        let seq = answer.seq?;
        let first = self.acked.is_none();
        self.acked = Some(seq);
        // Looked up before the queue is pruned: the answer is about `seq`,
        // which is exactly the entry the prune is about to drop.
        let recorded = self.own_answer(seq);
        let adopt = recorded.is_none() && first;

        // Everything up to and including `seq` is now the server's, so it
        // leaves the queue whatever happens next — unless the client has
        // never heard of `seq`, in which case nothing in the queue is the
        // server's and all of it is still in flight.
        let (replay, prune) = if recorded.is_none() && first {
            (self.sent.iter().copied().collect::<Vec<Sent>>(), false)
        } else {
            (
                self.sent.iter().copied().filter(|s| s.seq > seq).collect(),
                true,
            )
        };
        if prune {
            self.sent.retain(|s| s.seq > seq);
        }

        let own = match recorded {
            Some(state) => state,
            // The very first answer the client receives is the server's state
            // for a moment the client never simulated — it joined into a body
            // the server had already been ticking, or its first request
            // failed. There is nothing to compare it with, so it is adopted
            // and the inputs the server has not seen are replayed on top.
            None if first => PlayerState {
                position: answer.position,
                velocity: answer.velocity,
                grounded: answer.grounded,
            },
            None => return None,
        };
        let dx = answer.position[0] - own.position[0];
        let dy = answer.position[1] - own.position[1];
        let dz = answer.position[2] - own.position[2];
        self.error = (dx * dx + dy * dy + dz * dz).sqrt();

        if !self.reconcile {
            return None;
        }
        self.corrections += 1;
        Some(Plan {
            position: answer.position,
            velocity: answer.velocity,
            replay,
            // An adopted answer is a body the client never simulated, so the
            // camera goes with it rather than being dragged across the
            // country to catch up.
            snap: adopt || self.error > 2.0,
            offset: [-dx, -dy, -dz],
        })
    }

    /// Ease the camera offset toward nothing. A correction of more than two
    /// blocks is not lag — it is a different world — and snaps instead.
    pub fn decay(&mut self, dt: f32) {
        let k = (1.0 - (-dt * 12.0).exp()).clamp(0.0, 1.0);
        for axis in 0..3 {
            self.ease[axis] *= 1.0 - k;
            if self.ease[axis].abs() < 1e-4 {
                self.ease[axis] = 0.0;
            }
        }
    }

    /// The body changed shape — a mount or a dismount — and the server put
    /// it somewhere new. Everything in flight was simulated by a body that
    /// no longer exists, so it is dropped and the next answer is adopted:
    /// `acked` goes back to `None`, which is the same situation as the very
    /// first answer of a session (a body the client never simulated).
    ///
    /// The input **numbers** are not reset. The server has already consumed
    /// some of them and ignores an input it has taken; a client that started
    /// again at 1 would be sending inputs the server silently drops.
    pub fn forget_pending(&mut self) {
        self.sent.clear();
        self.acked = None;
    }
}

/// What a correction asks the client to do.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Where the body goes: the server's answer.
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    /// The inputs the server has not seen, to be replayed.
    pub replay: Vec<Sent>,
    /// A correction of more than two blocks snaps rather than eases.
    pub snap: bool,
    /// How far the camera was, relative to where the body now is.
    pub offset: [f32; 3],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(x: f32) -> PlayerState {
        PlayerState {
            position: [x, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        }
    }

    fn walking(seq: u64, x: f32) -> Sent {
        Sent {
            seq,
            input: PlayerInput {
                forward: 1.0,
                ..Default::default()
            },
            state: state(x),
        }
    }

    #[test]
    fn inputs_are_numbered_in_order() {
        let mut p = Predictor::new();
        assert_eq!(p.record(PlayerInput::default(), state(0.0)), 1);
        assert_eq!(p.record(PlayerInput::default(), state(1.0)), 2);
        assert_eq!(p.pending_len(), 2);
    }

    #[test]
    fn an_answer_for_the_same_input_agrees_and_changes_nothing() {
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        p.record(PlayerInput::default(), state(2.0));
        let plan = p.plan(&Answer {
            seq: Some(1),
            position: [1.0, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        });
        assert!(p.error < 1e-6, "the two answers disagree by {}", p.error);
        let plan = plan.expect("a plan");
        assert_eq!(plan.replay.len(), 1, "input 2 has not been seen yet");
        assert!(!plan.snap);
    }

    #[test]
    fn the_error_is_measured_for_the_same_input_not_the_current_one() {
        // The client is at 3.0 and the server's answer is about input 1, which
        // the client answered at 1.0. Comparing with the current position
        // would report 2.0 of error that is not there.
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        p.record(PlayerInput::default(), state(2.0));
        p.record(PlayerInput::default(), state(3.0));
        p.plan(&Answer {
            seq: Some(1),
            position: [1.0, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        });
        assert!(
            p.error < 1e-6,
            "the error was measured against the wrong input"
        );
    }

    #[test]
    fn a_failed_request_puts_its_inputs_back() {
        let mut p = Predictor::new();
        let a = p.record(PlayerInput::default(), state(1.0));
        let b = p.record(PlayerInput::default(), state(2.0));
        let pending = p.pending();
        assert_eq!(pending.len(), 2);
        // The request failed: the inputs must still be sent.
        p.requeue(&pending);
        assert_eq!(p.pending_len(), 2);
        assert_eq!(p.pending()[0].seq, a);
        assert_eq!(p.pending()[1].seq, b);
    }

    #[test]
    fn an_input_the_client_no_longer_has_is_not_requeued_twice() {
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        let pending = p.pending();
        p.requeue(&pending);
        assert_eq!(p.pending_len(), 1);
    }

    #[test]
    fn with_reconciliation_off_the_answer_is_measured_and_then_ignored() {
        let mut p = Predictor::new();
        p.reconcile = false;
        p.record(PlayerInput::default(), state(1.0));
        let plan = p.plan(&Answer {
            seq: Some(1),
            position: [4.0, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        });
        assert!(
            plan.is_none(),
            "the correction was applied with it switched off"
        );
        assert!((p.error - 3.0).abs() < 1e-6, "the error was not measured");
        assert_eq!(p.corrections, 0);
    }

    #[test]
    fn a_lie_is_followed_when_reconciliation_is_on() {
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        let plan = p
            .plan(&Answer {
                seq: Some(1),
                position: [4.0, 64.0, 8.0],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("a plan");
        assert_eq!(plan.position, [4.0, 64.0, 8.0]);
        assert!(
            plan.snap,
            "three blocks is not lag, it is a different world"
        );
        assert_eq!(p.corrections, 1);
    }

    #[test]
    fn a_small_correction_eases_rather_than_snapping() {
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        let plan = p
            .plan(&Answer {
                seq: Some(1),
                position: [1.4, 64.0, 8.0],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("a plan");
        assert!(!plan.snap);
        assert!((plan.offset[0] + 0.4).abs() < 1e-6);
    }

    #[test]
    fn the_acknowledged_inputs_leave_the_queue() {
        let mut p = Predictor::new();
        for i in 1..=5 {
            p.record(PlayerInput::default(), state(i as f32));
        }
        p.plan(&Answer {
            seq: Some(3),
            position: [3.0, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        });
        let pending = p.pending();
        assert_eq!(pending.len(), 2);
        assert_eq!(pending[0].seq, 4);
        assert_eq!(p.acked, Some(3));
    }

    #[test]
    fn an_answer_about_an_input_the_client_does_not_have_is_not_used() {
        // The first answer is adopted (see below), so this one is about a
        // *later* answer for an input the client does not have.
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        p.plan(&Answer {
            seq: Some(1),
            position: [1.0, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        });
        assert!(p
            .plan(&Answer {
                seq: Some(99),
                position: [0.0, 0.0, 0.0],
                velocity: [0.0, 0.0, 0.0],
                grounded: false,
            })
            .is_none());
    }

    #[test]
    fn the_ease_decays_to_nothing() {
        let mut p = Predictor::new();
        p.ease = [0.5, 0.0, 0.0];
        for _ in 0..200 {
            p.decay(1.0 / 60.0);
        }
        assert_eq!(p.ease, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn a_replayed_input_records_its_new_answer() {
        // The correction moved the body, so the answer the client had for
        // input 2 is stale. If the record kept the old one, the next
        // comparison would measure a difference the correction has already
        // removed and the client would correct itself for ever.
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        p.record(PlayerInput::default(), state(2.0));
        let plan = p
            .plan(&Answer {
                seq: Some(1),
                position: [4.0, 64.0, 8.0],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("a plan");
        assert_eq!(plan.replay.len(), 1);
        p.rerecord(2, state(5.0));
        assert_eq!(p.own_answer(2), Some(state(5.0)));
        // And the next answer, which agrees with the replayed one, reports no
        // error at all.
        p.plan(&Answer {
            seq: Some(2),
            position: [5.0, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        });
        assert!(p.error < 1e-6, "the error came back: {}", p.error);
    }

    #[test]
    fn the_first_answer_is_adopted_when_the_client_never_simulated_it() {
        // The client joined into a body the server had already been ticking:
        // its first answer is about an input the client does not have, and
        // there is nothing to compare it with. It is adopted, and everything
        // still in flight is replayed on top of it.
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        p.record(PlayerInput::default(), state(2.0));
        let plan = p
            .plan(&Answer {
                seq: Some(7),
                position: [40.0, 64.0, 8.0],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("the first answer is adopted");
        assert_eq!(plan.position, [40.0, 64.0, 8.0]);
        assert!(plan.snap);
        assert_eq!(plan.replay.len(), 2, "the inputs in flight are replayed");
        assert!(p.error < 1e-6);
    }

    #[test]
    fn a_later_answer_for_an_unknown_input_is_still_not_used() {
        // Adoption is for the first answer only: after that, an answer about
        // an input the client does not have is a bug somewhere else and is
        // not silently followed.
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        p.plan(&Answer {
            seq: Some(1),
            position: [1.0, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        });
        assert!(p
            .plan(&Answer {
                seq: Some(99),
                position: [900.0, 64.0, 8.0],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .is_none());
    }

    #[test]
    fn a_replay_carries_the_inputs_the_server_has_not_seen() {
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        p.record(PlayerInput::default(), state(2.0));
        p.record(PlayerInput::default(), state(3.0));
        let plan = p
            .plan(&Answer {
                seq: Some(1),
                position: [1.0, 64.0, 8.0],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("a plan");
        assert_eq!(plan.replay.len(), 2);
        assert_eq!(plan.replay[0].seq, 2);
        assert_eq!(plan.replay[1].seq, 3);
        let _ = walking(1, 1.0);
    }

    #[test]
    fn a_body_that_changed_shape_adopts_the_servers_next_answer() {
        // A mount puts the body somewhere new with a different shape. The
        // inputs in flight were simulated by the old body, so they go; the
        // next answer is adopted rather than compared with an answer the
        // client no longer has.
        let mut p = Predictor::new();
        p.record(PlayerInput::default(), state(1.0));
        p.record(PlayerInput::default(), state(2.0));
        p.plan(&Answer {
            seq: Some(1),
            position: [1.0, 64.0, 8.0],
            velocity: [0.0, 0.0, 0.0],
            grounded: true,
        });
        p.forget_pending();
        assert_eq!(p.pending_len(), 0);
        // The numbers keep going: the server has already consumed 1 and 2.
        assert_eq!(p.record(PlayerInput::default(), state(3.0)), 3);
        let plan = p
            .plan(&Answer {
                seq: Some(2),
                position: [40.0, 64.0, 40.0],
                velocity: [0.0, 0.0, 0.0],
                grounded: true,
            })
            .expect("the answer after a mount is adopted");
        assert!(plan.snap, "an adopted answer is a snap, not an ease");
        assert_eq!(plan.position, [40.0, 64.0, 40.0]);
        assert_eq!(
            plan.replay.len(),
            1,
            "the input after the mount is replayed"
        );
    }
}
