#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoreListingOptions {
    pub app_store_id: Option<String>,
    pub microsoft_store_id: Option<String>,
    pub play_store_package: Option<String>,
}
