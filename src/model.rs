use std::borrow::Cow;
pub struct CaputreRequest {
    pub method: String,
    pub uri: String,
    pub header: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub struct CaptureResponse {
    pub status: u16,
    pub header: Vec<(String, String)>,
    pub body: Vec<u8>,
}

pub struct CaptureExchange {
    pub id: u64,
    pub timestamp: std::time::SystemTime,
    pub request: CaputreRequest,
    pub response: CaptureResponse,
    pub latency: Option<std::time::Duration>,
}

impl CaputreRequest {
    pub fn body_as_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.body)
    }
}

impl CaptureResponse {
    pub fn body_as_text(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.body)
    }
}
