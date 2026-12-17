use super::*;
use reqwest::{blocking::Client, redirect::Policy};
use serde_json::{Value, json};
use std::{
    io::Read,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

pub struct Ollama {
    url: String,
    timeout: Duration,
}
impl Default for Ollama {
    fn default() -> Self {
        Self {
            url: "http://127.0.0.1:11434".into(),
            timeout: Duration::from_secs(120),
        }
    }
}
fn unavailable() -> Failure {
    error(
        Kind::Unavailable,
        "Confira o Ollama e o modelo instalado ou cole a resposta manualmente.",
    )
}
fn http(e: reqwest::Error) -> Failure {
    if e.is_timeout() {
        error(Kind::Timeout, "Ollama excedeu o prazo.")
    } else {
        unavailable()
    }
}
fn model(a: &Agent) -> Result<&str> {
    match &a.provider {
        Provider::Ollama { model } => Ok(model),
        _ => Err(error(Kind::Invalid, "Use a cópia manual.")),
    }
}
impl Ollama {
    fn request(&self, body: Option<Value>) -> Result<Value> {
        let client = Client::builder()
            .no_proxy()
            .redirect(Policy::none())
            .retry(reqwest::retry::never())
            .connect_timeout(Duration::from_secs(5))
            .timeout(self.timeout)
            .build()
            .map_err(http)?;
        let req = match body {
            Some(body) => client.post(format!("{}/api/chat", self.url)).json(&body),
            None => client.get(format!("{}/api/tags", self.url)),
        };
        let r = req.send().map_err(http)?;
        if !r.status().is_success() {
            return Err(unavailable());
        }
        let mut bytes = vec![];
        r.take(2097153)
            .read_to_end(&mut bytes)
            .map_err(|_| unavailable())?;
        if bytes.len() > 2097152 {
            return Err(unavailable());
        }
        serde_json::from_slice(&bytes).map_err(|_| unavailable())
    }
}
impl AgentClient for Ollama {
    fn probe(&self, a: &Agent) -> Result<()> {
        let m = model(a)?;
        if self.request(None)?["models"]
            .as_array()
            .is_some_and(|v| v.iter().any(|x| x["name"] == m))
        {
            Ok(())
        } else {
            Err(unavailable())
        }
    }
    fn complete(&self, p: &Prompt, c: &AtomicBool) -> Result<String> {
        let body = json!({"model":model(&p.agent)?,"messages":[{"role":"user","content":p.text}],"stream":false});
        let client = Self {
            url: self.url.clone(),
            timeout: self.timeout,
        };
        let (tx, rx) = mpsc::channel();
        let cancelled = || {
            error(
                Kind::Cancelled,
                "Pedido cancelado. O serviço pode continuar processando.",
            )
        };
        if c.load(Ordering::Acquire) {
            return Err(cancelled());
        }
        std::thread::spawn(move || {
            let _ = tx.send(client.request(Some(body)));
        });
        loop {
            let response = rx.recv_timeout(Duration::from_millis(40));
            if c.load(Ordering::Acquire) {
                return Err(cancelled());
            }
            match response {
                Ok(v) => {
                    return v?["message"]["content"]
                        .as_str()
                        .filter(|s| s.len() <= 524288)
                        .map(str::to_owned)
                        .ok_or_else(unavailable);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return Err(unavailable()),
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    fn server(body: &'static str, delay: u64) -> Ollama {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = l.accept().unwrap();
            let mut bytes = [0; 4096];
            let _ = stream.read(&mut bytes);
            std::thread::sleep(Duration::from_millis(delay));
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
        });
        Ollama {
            url,
            timeout: Duration::from_millis(300),
        }
    }
    #[test]
    fn isolated_http() {
        let p = Prompt {
            agent: Agent {
                id: Id::new_v4(),
                name: "a".into(),
                provider: Provider::Ollama {
                    model: "local".into(),
                },
            },
            text: "oi".into(),
        };
        let c = AtomicBool::new(false);
        server(r#"{"models":[{"name":"local"}]}"#, 0)
            .probe(&p.agent)
            .unwrap();
        let ok = r#"{"message":{"content":"olá"}}"#;
        assert_eq!(server(ok, 0).complete(&p, &c).unwrap(), "olá");
        assert!(server("{}", 0).complete(&p, &c).is_err());
        assert_eq!(
            server(ok, 600).complete(&p, &c).unwrap_err().kind,
            Kind::Timeout
        );
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_millis(20));
                c.store(true, Ordering::Release)
            });
            assert_eq!(
                server(ok, 200).complete(&p, &c).unwrap_err().kind,
                Kind::Cancelled
            );
        });
    }
}
