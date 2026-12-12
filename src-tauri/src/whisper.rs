use crate::settings::AppSettings;
use reqwest::multipart;
use std::sync::OnceLock;
use std::time::Duration;

const MODEL: &str = "gpt-transcribe";
const OPENAI_URL: &str = "https://api.openai.com/v1/audio/transcriptions";
const TRANSCRIPTIONS_PATH: &str = "/v1/audio/transcriptions";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(180);
const LOCAL_REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

/// Shared client, so repeated dictations reuse the open connection.
fn client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }

    let client = reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?;

    Ok(CLIENT.get_or_init(|| client))
}

/// The address the recording goes to. A local server never falls back to OpenAI.
pub fn transcription_url(settings: &AppSettings) -> Result<String, String> {
    if !settings.uses_local_server() {
        return Ok(OPENAI_URL.to_string());
    }

    let address = settings.local_server_url.trim().trim_end_matches('/');

    if address.is_empty() {
        return Err("Local server address not configured".to_string());
    }

    if !address.starts_with("http://") && !address.starts_with("https://") {
        return Err("Local server address must start with http:// or https://".to_string());
    }

    if address.ends_with(TRANSCRIPTIONS_PATH) {
        Ok(address.to_string())
    } else {
        Ok(format!("{}{}", address, TRANSCRIPTIONS_PATH))
    }
}

pub async fn transcribe(settings: &AppSettings, audio_data: &[u8]) -> Result<String, String> {
    let url = transcription_url(settings)?;
    let local = settings.uses_local_server();

    let part = multipart::Part::bytes(audio_data.to_vec())
        .file_name("audio.wav")
        .mime_str("audio/wav")
        .map_err(|e| e.to_string())?;

    let mut form = multipart::Form::new()
        .part("file", part)
        .text("model", MODEL)
        .text("languages[]", settings.api_language().to_string());

    for keyword in &settings.keywords {
        form = form.text("keywords[]", keyword.clone());
    }

    let mut request = client()?.post(&url).multipart(form);

    // The API key is only for OpenAI, a local server never sees it
    if local {
        request = request.timeout(LOCAL_REQUEST_TIMEOUT);
    } else {
        request = request.header("Authorization", format!("Bearer {}", settings.api_key));
    }

    let response = request.send().await.map_err(|e| {
        if local {
            format!("Local server not reachable at {}: {}", url, e)
        } else {
            format!("Request failed: {}", e)
        }
    })?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        if local {
            return Err(format!("Local server error {}: {}", status, body));
        }
        return Err(format!("API error {}: {}", status, body));
    }

    let result: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    let text = result["text"].as_str().ok_or("No text in response")?;

    if text.trim().is_empty() {
        return Err("No speech recognized. Check the microphone permission.".to_string());
    }

    Ok(text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::TranscriptionProvider;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn local_settings(url: &str) -> AppSettings {
        AppSettings {
            api_key: "sk-test-key".to_string(),
            transcription_provider: TranscriptionProvider::LocalServer,
            local_server_url: url.to_string(),
            ..AppSettings::default()
        }
    }

    /// A short silent WAV, enough for the request body.
    fn silent_wav() -> Vec<u8> {
        let mut data = Vec::new();
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 16000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::new(std::io::Cursor::new(&mut data), spec).unwrap();
        for _ in 0..1600 {
            writer.write_sample(0i16).unwrap();
        }
        writer.finalize().unwrap();
        data
    }

    #[test]
    fn test_openai_url_by_default() {
        let settings = AppSettings::default();
        assert_eq!(transcription_url(&settings).unwrap(), OPENAI_URL);
    }

    #[test]
    fn test_local_url_gets_the_transcriptions_path() {
        for address in [
            "http://localhost:8080",
            "http://localhost:8080/",
            " http://localhost:8080 ",
            "http://localhost:8080/v1/audio/transcriptions",
        ] {
            let url = transcription_url(&local_settings(address)).unwrap();
            assert_eq!(url, "http://localhost:8080/v1/audio/transcriptions");
            assert!(!url.contains("openai.com"));
        }
    }

    #[test]
    fn test_local_without_address_does_not_fall_back_to_openai() {
        let err = transcription_url(&local_settings("")).unwrap_err();
        assert!(err.contains("not configured"));

        let err = transcription_url(&local_settings("localhost:8080")).unwrap_err();
        assert!(err.contains("http://"));
    }

    #[tokio::test]
    async fn test_local_server_gets_audio_without_api_key() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());

        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buffer = [0u8; 8192];
            // Read until the multipart body is complete
            loop {
                let n = socket.read(&mut buffer).await.unwrap();
                request.extend_from_slice(&buffer[..n]);
                if n == 0 || String::from_utf8_lossy(&request).contains("--\r\n") {
                    break;
                }
            }
            let body = r#"{"text":"Hallo Welt"}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            socket.write_all(response.as_bytes()).await.unwrap();
            String::from_utf8_lossy(&request).to_string()
        });

        let text = transcribe(&local_settings(&address), &silent_wav())
            .await
            .unwrap();
        assert_eq!(text, "Hallo Welt");

        let request = server.await.unwrap();
        assert!(request.starts_with("POST /v1/audio/transcriptions HTTP/1.1"));
        assert!(request.contains("name=\"file\""));
        assert!(!request.to_lowercase().contains("authorization"));
        assert!(!request.contains("sk-test-key"));
    }

    #[tokio::test]
    async fn test_unreachable_local_server_gives_an_error() {
        // Take a free port and close it again, so nothing listens there
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);

        let err = transcribe(&local_settings(&address), &silent_wav())
            .await
            .unwrap_err();
        assert!(err.starts_with("Local server not reachable at http://127.0.0.1:"));
    }

    /// Runs against a real server, for example:
    /// TAUROPHONE_TEST_SERVER=http://localhost:8080 TAUROPHONE_TEST_WAV=dictation.wav \
    ///   cargo test local_server_end_to_end -- --ignored --nocapture
    #[tokio::test]
    #[ignore]
    async fn test_local_server_end_to_end() {
        let address = std::env::var("TAUROPHONE_TEST_SERVER").expect("TAUROPHONE_TEST_SERVER");
        let wav = std::env::var("TAUROPHONE_TEST_WAV").expect("TAUROPHONE_TEST_WAV");
        let audio = std::fs::read(wav).unwrap();

        let text = transcribe(&local_settings(&address), &audio).await.unwrap();
        println!("{}", text);
        assert!(!text.trim().is_empty());
    }
}
