//! The client's ears: WebAudio, fed by the sounds the server serves.
//!
//! The client decides **nothing** about what a sound is (D24): it fetches
//! `/sounds.json`, fetches each WAV, decodes it and plays it. What it does
//! decide is when — a footstep when a footstep is due, the wind's gain from
//! the altitude, the town's from the distance — and those decisions are pure
//! functions in `sound_plan.rs`, where they are tested natively.
//!
//! Every play is counted. A headless browser has no ears, so the proof of
//! this module is the record of what was played, how often and at what gain
//! — which is why `stats` exists and why nothing here is fire-and-forget.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, GainNode, StereoPannerNode};

use crate::net::{fetch_bytes, fetch_text};

/// The client's audio: one context, one master gain, the decoded buffers,
/// and the two beds that run for ever.
pub struct Audio {
    context: AudioContext,
    master: GainNode,
    buffers: RefCell<HashMap<String, AudioBuffer>>,
    /// The gain node of each running bed, so its level can be moved.
    beds: RefCell<HashMap<String, GainNode>>,
    /// How many times each sound has been started, for the proof.
    played: RefCell<HashMap<String, u32>>,
    /// The last sound started, and what it was for.
    last: RefCell<String>,
    /// How many positional one-shots have been started, and the pan the last
    /// one was given. A headless browser has no ears, so the proof of
    /// positioning is this record, not a listening test.
    panned: Cell<u32>,
    last_pan: Cell<f32>,
    volume: Cell<f32>,
    /// How many sounds the manifest named and how many decoded. A sound
    /// that failed to decode is a silent game with no error, which is the
    /// worst kind.
    expected: Cell<usize>,
}

impl Audio {
    pub fn new() -> Result<Self, JsValue> {
        let context = AudioContext::new()?;
        let master = context.create_gain()?;
        master
            .connect_with_audio_node(&context.destination())
            .map_err(|e| JsValue::from_str(&format!("the master gain will not connect: {e:?}")))?;
        Ok(Self {
            context,
            master,
            buffers: RefCell::new(HashMap::new()),
            beds: RefCell::new(HashMap::new()),
            played: RefCell::new(HashMap::new()),
            last: RefCell::new(String::new()),
            panned: Cell::new(0),
            last_pan: Cell::new(0.0),
            volume: Cell::new(0.8),
            expected: Cell::new(0),
        })
    }

    /// Fetch the manifest and every sound it names. A sound that does not
    /// decode is reported rather than swallowed.
    pub async fn load(&self) -> Result<(), JsValue> {
        let text = fetch_text("/sounds.json").await?;
        let manifest: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| JsValue::from_str(&format!("the sound manifest is not JSON: {e}")))?;
        let list = manifest
            .get("sounds")
            .and_then(|s| s.as_array())
            .cloned()
            .unwrap_or_default();
        self.expected.set(list.len());
        for entry in list {
            let Some(name) = entry.get("name").and_then(|n| n.as_str()) else {
                continue;
            };
            let Some(file) = entry.get("file").and_then(|f| f.as_str()) else {
                continue;
            };
            let bytes = fetch_bytes(&format!("/sounds/{file}")).await?;
            let buffer: ArrayBuffer = Uint8Array::from(bytes.as_slice()).buffer();
            let decoded = JsFuture::from(self.context.decode_audio_data(&buffer)?)
                .await?
                .dyn_into::<AudioBuffer>()?;
            self.buffers.borrow_mut().insert(name.to_string(), decoded);
        }
        Ok(())
    }

    /// The browser will not start audio until the player has done something;
    /// this is called from the first key or click.
    pub fn resume(&self) {
        if let Ok(promise) = self.context.resume() {
            let _ = promise;
        }
    }

    /// Play a one-shot. Returns whether it was played: a name the client
    /// never loaded is a bug worth seeing, not a silence worth ignoring.
    pub fn play(&self, name: &str, gain: f32) -> bool {
        let Some(buffer) = self.buffers.borrow().get(name).cloned() else {
            return false;
        };
        let Ok(source) = self.context.create_buffer_source() else {
            return false;
        };
        let Ok(node) = self.context.create_gain() else {
            return false;
        };
        source.set_buffer(Some(&buffer));
        node.gain().set_value(gain);
        if source.connect_with_audio_node(&node).is_err() {
            return false;
        }
        if node.connect_with_audio_node(&self.master).is_err() {
            return false;
        }
        if source.start().is_err() {
            return false;
        }
        *self
            .played
            .borrow_mut()
            .entry(name.to_string())
            .or_insert(0) += 1;
        *self.last.borrow_mut() = name.to_string();
        true
    }

    /// Play a one-shot at a place in the world (D65): the same path as
    /// `play`, but through a stereo panner, so a sound made at a block or a
    /// horse sits to the side it is actually on. The gain and the pan are
    /// decided by `sound_plan::position_of`, a pure function; this only
    /// builds the nodes. `pan` is -1 the left ear to +1 the right.
    pub fn play_panned(&self, name: &str, gain: f32, pan: f32) -> bool {
        let Some(buffer) = self.buffers.borrow().get(name).cloned() else {
            return false;
        };
        let Ok(source) = self.context.create_buffer_source() else {
            return false;
        };
        let Ok(node) = self.context.create_gain() else {
            return false;
        };
        let Ok(panner) = self.context.create_stereo_panner() else {
            return false;
        };
        source.set_buffer(Some(&buffer));
        node.gain().set_value(gain);
        panner.pan().set_value(pan.clamp(-1.0, 1.0));
        if source.connect_with_audio_node(&node).is_err()
            || node.connect_with_audio_node(&panner).is_err()
            || panner.connect_with_audio_node(&self.master).is_err()
            || source.start().is_err()
        {
            return false;
        }
        *self
            .played
            .borrow_mut()
            .entry(name.to_string())
            .or_insert(0) += 1;
        self.panned.set(self.panned.get() + 1);
        self.last_pan.set(pan);
        *self.last.borrow_mut() = name.to_string();
        true
    }

    /// Start a bed, if it is not running already. A bed that is started
    /// twice is two winds, and two winds is louder than one wind should be.
    pub fn start_bed(&self, name: &str, gain: f32) -> bool {
        if self.beds.borrow().contains_key(name) {
            return true;
        }
        let Some(buffer) = self.buffers.borrow().get(name).cloned() else {
            return false;
        };
        let Ok(source) = self.context.create_buffer_source() else {
            return false;
        };
        let Ok(node) = self.context.create_gain() else {
            return false;
        };
        source.set_buffer(Some(&buffer));
        source.set_loop(true);
        node.gain().set_value(gain);
        if source.connect_with_audio_node(&node).is_err()
            || node.connect_with_audio_node(&self.master).is_err()
            || source.start().is_err()
        {
            return false;
        }
        self.beds.borrow_mut().insert(name.to_string(), node);
        *self
            .played
            .borrow_mut()
            .entry(name.to_string())
            .or_insert(0) += 1;
        true
    }

    /// Move a bed's level. The change is eased over a tenth of a second
    /// rather than stepped: a wind that jumps from a murmur to a gale in one
    /// sample is a click, and the whole point of a bed is that it does not
    /// click.
    pub fn set_bed_gain(&self, name: &str, gain: f32) {
        if let Some(node) = self.beds.borrow().get(name) {
            let _ = node
                .gain()
                .set_target_at_time(gain, self.context.current_time(), 0.1);
        }
    }

    /// The master volume, 0 to 1.
    pub fn set_volume(&self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        self.volume.set(volume);
        self.master.gain().set_value(volume);
    }

    pub fn volume(&self) -> f32 {
        self.volume.get()
    }

    /// What the client has loaded and played, for the HUD and the proofs.
    pub fn stats(&self) -> serde_json::Value {
        let buffers = self.buffers.borrow();
        let played = self.played.borrow();
        let beds = self.beds.borrow();
        let mut names: Vec<&String> = buffers.keys().collect();
        names.sort();
        let mut counts: Vec<serde_json::Value> = played
            .iter()
            .map(|(name, count)| serde_json::json!({ "name": name, "count": count }))
            .collect();
        counts.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        serde_json::json!({
            "state": format!("{:?}", self.context.state()),
            "loaded": names,
            "expected": self.expected.get(),
            "played": counts,
            "beds": beds.keys().cloned().collect::<Vec<_>>(),
            // The positioning record (D65): how many one-shots went through
            // the panner, and the pan the last one was given. tools/proofs/
            // audio.py measures this; a headless browser has no ears.
            "panned": self.panned.get(),
            "last_pan": self.last_pan.get(),
            // The level each running bed is at, read back from the page's
            // own graph: the proof measures the wind and the town without
            // trusting the client's word for what it planned. Keyed by name,
            // which is what tools/proofs/audio.py reads.
            "bed_gains": beds
                .iter()
                .map(|(name, node)| (name.clone(), serde_json::json!(node.gain().value())))
                .collect::<serde_json::Map<String, serde_json::Value>>(),
            "last": *self.last.borrow(),
            "volume": self.volume.get(),
            "sample_rate": self.context.sample_rate(),
        })
    }
}

/// The type of the buffer the decoder is handed, kept so the intent is
/// visible at the call site.
pub type Decoded = AudioBufferSourceNode;
