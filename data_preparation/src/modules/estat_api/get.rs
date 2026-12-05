use reqwest::blocking;
use serde::Serialize;

use super::EstatError;

pub(crate) struct EstatClient(blocking::Client);

impl EstatClient {
    pub(crate) fn new() -> Result<Self, EstatError> {
        Ok(Self(blocking::Client::builder().build()?))
    }

    pub(super) fn get(&self, url: &str, query: &impl Serialize) -> Result<String, EstatError> {
        Ok(self
            .0
            .get(url)
            .query(query)
            .send()?
            .error_for_status()?
            .text()?)
    }

    /// Download a binary file from e-Stat's official file endpoint.
    pub(crate) fn get_excel_file(&self, stat_inf_id: &str) -> Result<Vec<u8>, EstatError> {
        let response = self
            .0
            .get("https://www.e-stat.go.jp/stat-search/file-download")
            .query(&[("statInfId", stat_inf_id), ("fileKind", "0")])
            .send()?
            .error_for_status()?;
        Ok(response.bytes()?.to_vec())
    }
}
