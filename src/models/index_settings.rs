use ::chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_with::formats::Flexible;
use serde_with::TimestampMilliSeconds;
use serde_with::{serde_as, DisplayFromStr};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IndexSettings {
    settings: Settings,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Settings {
    index: Index,
}

#[serde_with::serde_as]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Index {
    #[serde_as(as = "TimestampMilliSeconds<String, Flexible>")]
    creation_date: DateTime<Utc>,
    #[serde_as(as = "DisplayFromStr")]
    number_of_replicas: u64,
    #[serde_as(as = "DisplayFromStr")]
    number_of_shards: u64,
    provided_name: String,
    uuid: String,
}

impl IndexSettings {
    pub fn get_number_of_replicas(&self) -> u64 {
        self.settings.index.number_of_replicas
    }
    pub fn get_number_of_shards(&self) -> u64 {
        self.settings.index.number_of_shards
    }
}
