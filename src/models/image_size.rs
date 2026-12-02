use serde::{Deserialize, Serialize};

/// The size of an image you upload for use in retention messages.
///
/// [imageSize](https://developer.apple.com/documentation/retentionmessaging/imagesize)
#[derive(Debug, Clone, Deserialize, Serialize, Hash, PartialEq, Eq)]
pub enum ImageSize {
    /// A full-size image for use as a message's main image: 3840 pixels wide,
    /// and from 160 to 2160 pixels tall, inclusive.
    #[serde(rename = "FULL_SIZE")]
    FullSize,

    /// A universal asset image for use as a message's main image: 5244 x 2950 pixels.
    #[serde(rename = "UNIVERSAL_ASSET")]
    UniversalAsset,

    /// A small image for use as a bullet point.
    #[serde(rename = "BULLET_POINT")]
    BulletPoint,

    /// A value the App Store sent that this version of the
    /// library does not support, preserved as received.
    #[serde(untagged)]
    NotSupported(String),
}

impl ImageSize {
    pub fn raw_value(&self) -> &str {
        match self {
            ImageSize::FullSize => "FULL_SIZE",
            ImageSize::UniversalAsset => "UNIVERSAL_ASSET",
            ImageSize::BulletPoint => "BULLET_POINT",
            ImageSize::NotSupported(value) => value.as_str(),
        }
    }
}
