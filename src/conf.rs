use twelf::config;
use twelf::reexports::serde::{Deserialize, Serialize};

#[config]
#[derive(Debug)]
pub struct Config {
    endpoint: Endpoint,
    indices: Vec<Index>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Endpoint {
    name: String,
    url: String,
    #[serde(default)]
    basic_auth: Option<BasicAuth>,
    #[serde(default)]
    root_certificates: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct BasicAuth {
    username: String,
    #[serde(default)]
    password: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Index {
    name: String,
    #[serde(default)]
    check_settings: Option<Vec<Setting>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Setting {
    name: String,
    value: String,
    data_type: DataType,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
enum DataType {
    Number,
    String,
}

// impl Default for CheckSettings {
//     fn default() -> Self {
//         Self {
//             number_of_shards: 1,
//             number_of_replicas: 1,
//         }
//     }
// }

impl Config {
    pub fn get_indices(&self) -> &Vec<Index> {
        &self.indices
    }
    pub fn get_endpoint(&self) -> &Endpoint {
        &self.endpoint
    }
}

impl BasicAuth {
    pub fn get_username(&self) -> &String {
        &self.username
    }
    pub fn get_password(&self) -> &Option<String> {
        &self.password
    }
}

impl Endpoint {
    pub fn get_name(&self) -> &String {
        &self.name
    }
    pub fn get_url(&self) -> &String {
        &self.url
    }
    pub fn get_root_certificates(&self) -> &Option<String> {
        &self.root_certificates
    }
    pub fn is_basic_auth(&self) -> bool {
        let mut result = false;
        if let Some(basic_auth) = &self.basic_auth {
            if let Some(_) = basic_auth.get_password() {
                result = true;
            }
        }
        result
    }
    pub fn get_username(&self) -> String {
        if let Some(basic_auth) = &self.basic_auth {
            let username = basic_auth.get_username();
            username.clone()
        } else {
            String::default()
        }
    }
    pub fn get_password(&self) -> Option<String> {
        if let Some(basic_auth) = &self.basic_auth {
            let password = basic_auth.get_password();
            return password.clone();
        }
        None
    }
}

impl Index {
    pub fn get_name(&self) -> &String {
        &self.name
    }
    // pub fn get_number_of_shards(&self) -> u64 {
    //     *&self.number_of_shards
    // }
    // pub fn get_number_of_replicas(&self) -> u64 {
    //     *&self.number_of_replicas
    // }
}
