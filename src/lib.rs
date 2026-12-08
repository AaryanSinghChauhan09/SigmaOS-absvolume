#![forbid(unsafe_code)]
//! SigmaOS-absvolume: audio volume model.
//!
//! Real implementation: mixer, levels, and validation.
//! Replaces the 2-line stub.

use std::collections::BTreeMap;
use std::fmt;

/// Volume channel.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct VolumeChannel {
    pub id: String,
    pub name: String,
    pub device: String,
    pub level: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VolumeError {
    EmptyName,
    DuplicateChannel(String),
    /// Level outside 0-100.
    LevelOutOfRange(u32),
    /// Channel id not registered.
    NotFound(String),
}

impl fmt::Display for VolumeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "channel name must not be empty"),
            Self::DuplicateChannel(id) => write!(f, "duplicate channel {:?}", id),
            Self::LevelOutOfRange(l) => write!(f, "volume level out of range: {l}"),
            Self::NotFound(id) => write!(f, "no such channel: {id}"),
        }
    }
}

impl std::error::Error for VolumeError {}

/// Audio volume manager.
pub struct AudioVolume {
    pub name: String,
    channels: BTreeMap<String, VolumeChannel>,
}

impl AudioVolume {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            channels: BTreeMap::new(),
        }
    }

    pub fn add_channel(&mut self, channel: VolumeChannel) -> Result<(), VolumeError> {
        if channel.name.trim().is_empty() {
            return Err(VolumeError::EmptyName);
        }
        if channel.level > 100 {
            return Err(VolumeError::LevelOutOfRange(channel.level));
        }
        let id = channel.id.clone();
        if self.channels.contains_key(&id) {
            return Err(VolumeError::DuplicateChannel(id.clone()));
        }
        self.channels.insert(id, channel);
        Ok(())
    }

    pub fn channel_count(&self) -> usize {
        self.channels.len()
    }

    /// Iterate over all channels in id order.
    pub fn channels(&self) -> impl Iterator<Item = &VolumeChannel> {
        self.channels.values()
    }

    pub fn get_channel(&self, id: &str) -> Option<&VolumeChannel> {
        self.channels.get(id)
    }

    /// Set a channel's volume level (0-100); fails if level out of range or unknown id.
    pub fn set_level(&mut self, id: &str, level: u32) -> Result<(), VolumeError> {
        if level > 100 {
            return Err(VolumeError::LevelOutOfRange(level));
        }
        match self.channels.get_mut(id) {
            Some(c) => {
                c.level = level;
                Ok(())
            }
            None => Err(VolumeError::NotFound(id.to_string())),
        }
    }

    /// Remove a channel by id.
    pub fn remove_channel(&mut self, id: &str) -> Option<VolumeChannel> {
        self.channels.remove(id)
    }

    /// Persist channels as JSON.
    pub fn save_to(&self, path: &std::path::Path) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct Persist<'a> {
            name: &'a str,
            channels: Vec<&'a VolumeChannel>,
        }
        let p = Persist {
            name: &self.name,
            channels: self.channels.values().collect(),
        };
        let json = serde_json::to_string_pretty(&p).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Load persisted state; missing file yields an empty manager.
    pub fn load_from(path: &std::path::Path) -> Result<Self, String> {
        #[derive(serde::Deserialize)]
        struct Persist {
            #[serde(default)]
            name: String,
            #[serde(default)]
            channels: Vec<VolumeChannel>,
        }
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::new("default"));
            }
            Err(e) => return Err(e.to_string()),
        };
        let p: Persist = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let mut v = Self::new(if p.name.is_empty() {
            "default".to_string()
        } else {
            p.name
        });
        for c in p.channels {
            let id = c.id.clone();
            v.channels.insert(id, c);
        }
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_volume_create_aaa() {
        let v = AudioVolume::new("My Volume");
        assert_eq!(v.name, "My Volume");
        assert_eq!(v.channel_count(), 0);
    }

    #[test]
    fn test_add_channel_aaa() {
        let mut v = AudioVolume::new("My Volume");
        let c = VolumeChannel {
            id: "c1".into(),
            name: "master".into(),
            device: "speaker".into(),
            level: 75,
        };
        v.add_channel(c).unwrap();
        assert_eq!(v.channel_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut v = AudioVolume::new("My Volume");
        let c = VolumeChannel {
            id: "x".into(),
            name: "".into(),
            device: "a".into(),
            level: 50,
        };
        assert!(v.add_channel(c).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut v = AudioVolume::new("My Volume");
        let c = VolumeChannel {
            id: "x".into(),
            name: "X".into(),
            device: "a".into(),
            level: 50,
        };
        v.add_channel(c).unwrap();
        let c2 = VolumeChannel {
            id: "x".into(),
            name: "X".into(),
            device: "a".into(),
            level: 50,
        };
        assert!(v.add_channel(c2).is_err());
    }
}
