//! GStreamer playback with a spectrum tap for the visuals.

use gst::prelude::*;
use std::path::Path;

pub const BANDS: usize = 64;

pub struct Engine {
    pub playbin: gst::Element,
}

impl Engine {
    pub fn new() -> Result<Self, String> {
        gst::init().map_err(|e| e.to_string())?;
        let playbin = gst::ElementFactory::make("playbin")
            .build()
            .map_err(|_| "GStreamer playbin not found (install gstreamer1.0-plugins-base)".to_string())?;
        // Optional: without plugins-good the player still works, just without bars.
        if let Ok(spectrum) = gst::ElementFactory::make("spectrum")
            .property("bands", 256u32)
            .property("threshold", -70i32)
            .property("interval", 40_000_000u64)
            .property("post-messages", true)
            .build()
        {
            playbin.set_property("audio-filter", &spectrum);
        }
        // Audio only: do not open a video window for files with cover-art streams.
        if let Ok(sink) = gst::ElementFactory::make("fakesink").build() {
            playbin.set_property("video-sink", &sink);
        }
        Ok(Self { playbin })
    }

    pub fn load(&self, path: &Path) {
        let _ = self.playbin.set_state(gst::State::Null);
        if let Ok(uri) = gst::glib::filename_to_uri(path, None) {
            self.playbin.set_property("uri", uri.as_str());
        }
    }

    pub fn play(&self) {
        let _ = self.playbin.set_state(gst::State::Playing);
    }

    pub fn pause(&self) {
        let _ = self.playbin.set_state(gst::State::Paused);
    }

    pub fn stop(&self) {
        let _ = self.playbin.set_state(gst::State::Null);
    }

    pub fn position(&self) -> Option<f64> {
        self.playbin.query_position::<gst::ClockTime>().map(|t| t.nseconds() as f64 / 1e9)
    }

    pub fn duration(&self) -> Option<f64> {
        self.playbin.query_duration::<gst::ClockTime>().map(|t| t.nseconds() as f64 / 1e9)
    }

    pub fn seek(&self, secs: f64) {
        let t = gst::ClockTime::from_nseconds((secs.max(0.0) * 1e9) as u64);
        let _ = self.playbin.seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT, t);
    }

    /// `v` is the slider position; cubed so it feels even to the ear.
    pub fn set_volume(&self, v: f64) {
        self.playbin.set_property("volume", v.clamp(0.0, 1.0).powi(3));
    }
}

/// Folds 256 linear FFT bins into BANDS log-spaced levels in 0..1.
pub fn levels(s: &gst::StructureRef) -> Option<[f64; BANDS]> {
    let mags = s.get::<gst::List>("magnitude").ok()?;
    let mags: Vec<f64> = mags.iter().filter_map(|v| v.get::<f32>().ok()).map(f64::from).collect();
    if mags.len() < 2 {
        return None;
    }
    let top = (mags.len() as f64) * 0.7;
    let mut out = [0.0; BANDS];
    for (i, o) in out.iter_mut().enumerate() {
        let lo = (top.powf(i as f64 / BANDS as f64) - 1.0).max(0.0) as usize;
        let hi = (top.powf((i + 1) as f64 / BANDS as f64) as usize).clamp(lo + 1, mags.len());
        let peak = mags[lo.min(hi - 1)..hi].iter().copied().fold(-70.0, f64::max);
        *o = ((peak + 70.0) / 60.0).clamp(0.0, 1.0);
    }
    Some(out)
}
