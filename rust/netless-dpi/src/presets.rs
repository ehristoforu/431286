use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DesyncMethod {
    None,
    Split,
    Multisplit,
    Fake,
    FakeSplit,
    Syndata,
    Multidisorder,
    HostFakeSplit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitPosition {
    /// Offset fixed by the profile (e.g. 681 bytes, as used by zapret presets).
    Fixed(u16),
    /// One byte after the end of the SNI host name.
    SniEndPlusOne,
    /// Around the middle of the second-level domain in the Host header.
    MidSld,
    /// Disabled.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fooling {
    None,
    BadSeq,
    Timestamp,
    Md5Sig,
}

/// A named, data-only strategy. Presets are data so they can be shipped, diffed
/// and validated without touching code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiPreset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub methods: Vec<DesyncMethod>,
    pub split: SplitPosition,
    /// Extra bytes of overlap between the first two segments.
    pub seq_overlap: u16,
    pub repeats: u8,
    pub fake_ttl: u8,
    pub fooling: Fooling,
    pub tcp_ports: Vec<u16>,
    pub udp_ports: Vec<u16>,
    /// Empty means "all profiles".
    pub services: Vec<String>,
    pub experimental: bool,
}

impl DpiPreset {
    pub fn has(&self, method: DesyncMethod) -> bool {
        self.methods.contains(&method)
    }
}

fn preset(
    id: &str,
    name: &str,
    description: &str,
    methods: &[DesyncMethod],
    split: SplitPosition,
    overlaps: u16,
    repeats: u8,
    fooling: Fooling,
    services: &[&str],
) -> DpiPreset {
    DpiPreset {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        methods: methods.to_vec(),
        split,
        seq_overlap: overlaps,
        repeats,
        fake_ttl: 8,
        fooling,
        tcp_ports: vec![80, 443, 2053, 2083, 2087, 2096, 8443],
        udp_ports: vec![443],
        services: services.iter().map(|s| (*s).to_string()).collect(),
        experimental: false,
    }
}

/// Presets transcribed from the open ZapretDroid/ByeDPI research profiles.
/// They are starting points, not guarantees: behaviour depends on the network.
pub fn presets() -> Vec<DpiPreset> {
    vec![
        preset(
            "general",
            "General",
            "Split + repeated fake QUIC segments. Baseline profile.",
            &[DesyncMethod::Fake, DesyncMethod::Split],
            SplitPosition::Fixed(1),
            0,
            6,
            Fooling::None,
            &["youtube", "discord", "google"],
        ),
        preset(
            "alt1",
            "ALT 1 - Multisplit 681",
            "TCP multisplit with sequence overlap inside the hello.",
            &[DesyncMethod::Multisplit],
            SplitPosition::Fixed(681),
            681,
            6,
            Fooling::None,
            &["youtube", "google"],
        ),
        preset(
            "alt2",
            "ALT 2 - Fake + Multisplit 652",
            "Layered fake segment followed by a multisplit.",
            &[DesyncMethod::Fake, DesyncMethod::Multisplit],
            SplitPosition::Fixed(652),
            652,
            6,
            Fooling::None,
            &["youtube", "discord", "google"],
        ),
        preset(
            "alt3",
            "ALT 3 - Host fake split",
            "Split before the Host header with an out-of-window sequence.",
            &[DesyncMethod::HostFakeSplit],
            SplitPosition::MidSld,
            0,
            6,
            Fooling::BadSeq,
            &["youtube", "discord"],
        ),
        preset(
            "alt4",
            "ALT 4 - Syndata + multidisorder",
            "Reordered first segments; useful on some CGNAT paths.",
            &[DesyncMethod::Syndata, DesyncMethod::Multidisorder],
            SplitPosition::SniEndPlusOne,
            0,
            14,
            Fooling::None,
            &["youtube", "discord", "google"],
        ),
        preset(
            "alt5",
            "ALT 5 - Bad sequence",
            "Large sequence offset in synthetic segments.",
            &[DesyncMethod::Fake],
            SplitPosition::Fixed(1),
            0,
            8,
            Fooling::BadSeq,
            &["youtube", "discord", "google"],
        ),
        preset(
            "alt6",
            "ALT 6 - Fake + fake split 664",
            "Fake segment and a split near the end of the SNI.",
            &[DesyncMethod::Fake, DesyncMethod::FakeSplit],
            SplitPosition::Fixed(664),
            664,
            6,
            Fooling::None,
            &["youtube", "discord", "google"],
        ),
        preset(
            "alt7",
            "ALT 7 - Multisplit 568 + timestamp",
            "Smaller overlap with timestamp fooling.",
            &[DesyncMethod::Multisplit],
            SplitPosition::Fixed(568),
            568,
            6,
            Fooling::Timestamp,
            &["youtube", "google"],
        ),
        preset(
            "alt8",
            "ALT 8 - Discord media",
            "Split tuned for Discord media endpoints.",
            &[DesyncMethod::Fake, DesyncMethod::Multisplit],
            SplitPosition::Fixed(679),
            679,
            6,
            Fooling::None,
            &["discord"],
        ),
        preset(
            "alt9",
            "ALT 9 - Protocol agnostic",
            "No hello parsing; cut after the second packet.",
            &[DesyncMethod::Fake, DesyncMethod::Split],
            SplitPosition::Fixed(1),
            0,
            12,
            Fooling::None,
            &[],
        ),
        preset(
            "alt10",
            "ALT 10 - Mid-SLD multisplit",
            "Split in the middle of the second-level domain.",
            &[DesyncMethod::Multisplit],
            SplitPosition::MidSld,
            0,
            6,
            Fooling::None,
            &["youtube", "google"],
        ),
    ]
}

pub fn preset_by_id(id: &str) -> Option<DpiPreset> {
    presets().into_iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_is_valid_and_unique() {
        let all = presets();
        assert!(all.len() >= 10);
        let mut ids = std::collections::BTreeSet::new();
        for preset in &all {
            assert!(ids.insert(preset.id.clone()), "duplicate {}", preset.id);
            assert!(!preset.name.is_empty());
            assert!(!preset.methods.is_empty());
            assert!(preset.repeats > 0);
            assert!(!preset.tcp_ports.is_empty());
        }
        assert!(preset_by_id("general").is_some());
        assert!(preset_by_id("does-not-exist").is_none());
    }
}
