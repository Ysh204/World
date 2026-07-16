use world_http::{HttpClient, HttpError, HttpMethod, HttpRequest, HttpResponse};
use bytes::Bytes;

/// Minimal Tokio HTTP client using raw TCP for the vertical slice.
#[derive(Debug, Clone, Default)]
pub struct TokioHttpClient;

impl TokioHttpClient {
    pub fn new() -> Self {
        Self
    }
}

impl HttpClient for TokioHttpClient {
    async fn request(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        if request.method != HttpMethod::Get {
            return Err(HttpError::Other("only GET supported in tokio adapter".into()));
        }

        let url = url_parse(&request.url)?;
        let host = url.0;
        let port = url.1;
        let path = url.2;

        let addr = format!("{host}:{port}");
        let mut stream = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            tokio::net::TcpStream::connect(&addr),
        )
        .await
        .map_err(|_| HttpError::Timeout)?
        .map_err(|e| HttpError::Connection(e.to_string()))?;

        let req = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
        stream
            .write_all(req.as_bytes())
            .await
            .map_err(|e| HttpError::Connection(e.to_string()))?;

        let mut buf = Vec::new();
        stream
            .read_to_end(&mut buf)
            .await
            .map_err(|e| HttpError::Connection(e.to_string()))?;

        parse_http_response(&buf)
    }
}

fn url_parse(url: &str) -> Result<(String, u16, String), HttpError> {
    let url = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
        .ok_or_else(|| HttpError::InvalidUrl(url.to_string()))?;
    let (host_port, path) = match url.split_once('/') {
        Some((hp, rest)) => (hp, format!("/{rest}")),
        None => (url, "/".to_string()),
    };
    let (host, port) = match host_port.split_once(':') {
        Some((h, p)) => (h.to_string(), p.parse().unwrap_or(80)),
        None => (host_port.to_string(), 80),
    };
    Ok((host, port, path))
}

fn parse_http_response(raw: &[u8]) -> Result<HttpResponse, HttpError> {
    let text = std::str::from_utf8(raw).map_err(|e| HttpError::Other(e.to_string()))?;
    let (head, body) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| HttpError::Other("malformed response".into()))?;
    let mut lines = head.lines();
    let status_line = lines.next().ok_or_else(|| HttpError::Other("no status".into()))?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(500);
    let mut headers = Vec::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    Ok(HttpResponse {
        status,
        headers,
        body: Bytes::copy_from_slice(body.as_bytes()),
    })
}
