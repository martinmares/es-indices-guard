// Only dynamic values can change: https://www.elastic.co/guide/en/elasticsearch/reference/current/index-modules.html#dynamic-index-settings
pub enum SettingValue {
    NumberValue(u64),
    StringValue(String),
}
