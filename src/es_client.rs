// use std::time::Duration;
use std::vec;

// use logging_timer::time;
// use serde_json::Value;

use crate::conf::{Check, Endpoint, Index};
use crate::models::index_settings::IndexSettings;
// use crate::models::scroll_response::{Document, ScrollResponse};
use crate::models::server_info::ServerInfo;
use crate::models::setting::SettingValue;
use log::{debug, info, warn};

use reqwest::{Client, RequestBuilder};

const BULK_OPER_INDEX: &str = "index";
const BULK_OPER_CREATE: &str = "create";
const DEFAULT_DOC_TYPE: &str = "_doc"; // ! from elastic version_major=7 is "_doc" default type!
const NUMBER_OF_REPLICAS: &str = "number_of_replicas";
#[derive(Debug, Clone)]
pub struct EsClient {
    endpoint: Endpoint,
    http_client: Client,
    server_info: Option<ServerInfo>,
}

fn inject_auth(request_builder: RequestBuilder, endpoint: Endpoint) -> RequestBuilder {
    if endpoint.is_basic_auth() {
        request_builder.basic_auth(endpoint.get_username(), endpoint.get_password())
    } else {
        request_builder
    }
}

impl EsClient {
    // pub async fn get_info(&self) -> Option<String> {}

    pub fn new(endpoint: Endpoint, http_client: Client) -> Self {
        Self {
            endpoint,
            http_client,
            server_info: None,
        }
    }

    async fn call_get(
        &mut self,
        path: &str,
        query: &Vec<(String, String)>,
        headers: &Vec<(String, String)>,
    ) -> Option<String> {
        let url = format!("{}{}", self.endpoint.get_url(), path);
        debug!("Getting url: {}", url);
        let mut request_builder = self.http_client.get(url).query(&query);

        for (key, val) in headers {
            request_builder = request_builder.header(key, val);
        }

        let endpoint = self.endpoint.clone();
        request_builder = inject_auth(request_builder, endpoint);

        let call = request_builder.send().await;
        if let Ok(call) = call {
            let text = call.text().await;
            if let Ok(text) = text {
                return Some(text);
            }
        }

        todo!("Implement empty response!")
    }

    async fn call_post(
        &mut self,
        path: &str,
        query: &Vec<(String, String)>,
        headers: &Vec<(String, String)>,
        body: &String,
    ) -> Option<(u16, String)> {
        let url = format!("{}{}", self.endpoint.get_url(), path);
        debug!("Posting url: {}", url);
        let mut request_builder = self.http_client.post(url).query(&query).body(body.clone());

        for (key, val) in headers {
            request_builder = request_builder.header(key, val);
        }

        let endpoint = self.endpoint.clone();
        request_builder = inject_auth(request_builder, endpoint);

        let call = request_builder.send().await;

        if let Ok(call) = call {
            let code = call.status().as_u16();

            let text = call.text().await;
            if let Ok(text) = text {
                debug!("Post response code: {}, text: {}", code, text);
                return Some((code, text));
            }
        }

        todo!("Implement empty response!")
    }

    async fn call_put(
        &mut self,
        path: &str,
        query: &Vec<(String, String)>,
        headers: &Vec<(String, String)>,
        body: &String,
    ) -> Option<String> {
        let url = format!("{}{}", self.endpoint.get_url(), path);
        debug!("Posting url: {}", url);
        let mut request_builder = self.http_client.put(url).query(&query).body(body.clone());

        for (key, val) in headers {
            request_builder = request_builder.header(key, val);
        }

        let endpoint = self.endpoint.clone();
        request_builder = inject_auth(request_builder, endpoint);

        let call = request_builder.send().await;
        if let Ok(call) = call {
            let text = call.text().await;
            if let Ok(text) = text {
                debug!("Put response text: {}", text);
                return Some(text);
            }
        }

        todo!("Implement empty response!")
    }

    async fn call_delete(
        &mut self,
        path: &str,
        query: &Vec<(String, String)>,
        headers: &Vec<(String, String)>,
        body: &String,
    ) -> Option<String> {
        let url = format!("{}{}", self.endpoint.get_url(), path);
        debug!("Deleting url: {}", url);
        let mut request_builder = self
            .http_client
            .delete(url)
            .query(&query)
            .body(body.clone());

        for (key, val) in headers {
            request_builder = request_builder.header(key, val);
        }

        let endpoint = self.endpoint.clone();
        request_builder = inject_auth(request_builder, endpoint);

        let call = request_builder.send().await;
        if let Ok(call) = call {
            let text = call.text().await;
            if let Ok(text) = text {
                debug!("Post response text: {}", text);
                return Some(text);
            }
        }

        todo!("implement empty response!")
    }

    async fn server_info(&mut self) -> Option<ServerInfo> {
        let resp = self.call_get("/", &vec![], &vec![]).await;
        if let Some(value) = resp {
            let json: ServerInfo =
                serde_json::from_str(&value).expect("incorrect response for ServerInfo struct");
            return Some(json);
        }

        None
    }

    pub async fn detect_server(&mut self) {
        self.server_info = self.server_info().await;
    }

    async fn fix_setting(
        &mut self,
        index_name: String,
        setting_name: String,
        setting_value: SettingValue,
    ) -> &Self {
        // Update API: https://www.elastic.co/guide/en/elasticsearch/reference/current/indices-update-settings.html
        let headers = &vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Accept-encoding".to_string(), "gzip".to_string()),
        ];
        match setting_value {
            SettingValue::NumberValue(number_value) => {
                let resp = self
                    .call_put(
                        &format!("/{}/_settings", index_name),
                        &vec![],
                        &headers,
                        &format!(
                            "{{ \"index\" : {{ \"{}\" : {} }} }}",
                            setting_name, number_value
                        ),
                    )
                    .await;
                info!("Fix settings resp: {:?}", resp);
            }
            SettingValue::StringValue(string_value) => {
                let resp = self
                    .call_put(
                        &format!("/{}/_settings", index_name),
                        &vec![],
                        &headers,
                        &format!(
                            "{{ \"index\" : {{ \"{}\" : \"{}\" }} }}",
                            setting_name, string_value
                        ),
                    )
                    .await;
                info!("Fix settings resp: {:?}", resp);
            }
        }

        self
    }

    pub async fn check_settings(&mut self, index: &Index) -> &Self {
        let index_name = index.get_name();
        let resp = self
            .call_get(&format!("/{}/_settings", index_name), &vec![], &vec![])
            .await;

        if let Some(value) = resp {
            let json_value_result: Result<serde_json::Value, serde_json::Error> =
                serde_json::from_str(&value);
            if let Ok(json_value) = json_value_result {
                if let Some(obj) = json_value.as_object() {
                    if !obj.contains_key("error") && !obj.contains_key("status") {
                        let keys = obj.keys();
                        if keys.len() >= 1 {
                            for real_index_name in keys {
                                info!("Real index name: {:#?}", real_index_name);
                                if let Some(real_index_val) = obj.get(real_index_name) {
                                    let index_settings_from: Result<
                                        IndexSettings,
                                        serde_json::Error,
                                    > = serde_json::from_value(real_index_val.clone());
                                    if let Ok(index_settings) = index_settings_from {
                                        debug!("IndexSettings loaded: {:?}", index_settings);
                                        if let Some(checks) = index.get_checks() {
                                            for check in checks {
                                                match check {
                                                    Check::NumberOfShards {
                                                        number_of_shards,
                                                        repair,
                                                    } => {
                                                        if *number_of_shards
                                                            != index_settings.get_number_of_shards()
                                                        {
                                                            if *repair {
                                                                warn!("Can't repair number of shards, create new index with correct settings!")
                                                            }
                                                        } else {
                                                            info!("Number of shards is same as you expected")
                                                        }
                                                    }
                                                    Check::NumberOfReplicas {
                                                        number_of_replicas,
                                                        repair,
                                                    } => {
                                                        if *number_of_replicas
                                                            != index_settings
                                                                .get_number_of_replicas()
                                                        {
                                                            if *repair {
                                                                warn!("Number of replicas need repair!");
                                                                self.fix_setting(
                                                                    real_index_name.clone(),
                                                                    NUMBER_OF_REPLICAS.to_string(),
                                                                    SettingValue::NumberValue(
                                                                        *number_of_replicas,
                                                                    ),
                                                                )
                                                                .await;
                                                                info!(
                                                                    "Settings \"{}\" fixed!",
                                                                    NUMBER_OF_REPLICAS
                                                                );
                                                            }
                                                        } else {
                                                            info!("Number of replicas is same as you expected")
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        self
    }

    pub fn print_server_info(&mut self) {
        if let Some(server_info) = &self.server_info {
            info!(
                "Server details (hostname={}, name={}, uuid={}, version_major={}, version={}, lucene={})",
                server_info.get_hostname(),
                server_info.get_name(),
                server_info.get_uuid(),
                server_info.get_version_major(),
                server_info.get_version(),
                server_info.get_lucene_version()
            );
        }
    }
}
