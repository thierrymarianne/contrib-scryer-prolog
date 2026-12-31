use bytes::{Bytes, buf::Reader};
use std::convert::Infallible;
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use futures::stream::{self, Stream};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
use tokio_rustls::rustls::{ServerConfig, crypto::ring};
use tokio_rustls::{TlsAcceptor, server::TlsStream};

use warp::http;

const TLS_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct HttpListener {
    pub incoming: std::sync::mpsc::Receiver<HttpRequest>,
    pub warp_shutdown: Arc<Notify>,
}

pub struct HttpRequest {
    pub request_data: HttpRequestData,
    pub response: HttpResponse,
}

pub type HttpResponse = Arc<(Mutex<bool>, Mutex<Option<warp::reply::Response>>, Condvar)>;

pub struct HttpRequestData {
    pub method: http::Method,
    pub headers: http::HeaderMap,
    pub path: String,
    pub query: String,
    pub body: Reader<Bytes>,
}

/// The TLS connections made to an address, once their handshake is done.
///
/// Each handshake has its own task, so a slow client holds nobody else up. The
/// key and the certificates are PEM texts. The address is bound on return, and
/// released once the stream is dropped. Call it from within a Tokio runtime.
pub fn tls_connections(
    addr: SocketAddr,
    key: &str,
    cert: &str,
) -> io::Result<impl Stream<Item = Result<TlsStream<TcpStream>, Infallible>> + Send + use<>> {
    let acceptor = TlsAcceptor::from(Arc::new(tls_config(key, cert)?));
    let listener = std::net::TcpListener::bind(addr)?;
    listener.set_nonblocking(true)?;
    let listener = TcpListener::from_std(listener)?;
    let (sender, receiver) = tokio::sync::mpsc::channel(64);

    tokio::spawn(async move {
        loop {
            let tcp = tokio::select! {
                _ = sender.closed() => return,
                accepted = listener.accept() => match accepted {
                    Ok((tcp, _)) => tcp,
                    Err(_) => {
                        // Such as no file descriptor left: do not spin on it.
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    }
                },
            };
            let (acceptor, sender) = (acceptor.clone(), sender.clone());
            tokio::spawn(async move {
                let _ = tcp.set_nodelay(true);
                let handshake = tokio::time::timeout(TLS_HANDSHAKE_TIMEOUT, acceptor.accept(tcp));
                if let Ok(Ok(connection)) = handshake.await {
                    let _ = sender.send(Ok(connection)).await;
                }
            });
        }
    });

    Ok(Box::pin(stream::unfold(receiver, |mut receiver| async {
        receiver
            .recv()
            .await
            .map(|connection| (connection, receiver))
    })))
}

// Deprecated for its lack of post-quantum key exchange; the other provider needs
// a C toolchain to build.
#[allow(deprecated)]
fn tls_config(key: &str, cert: &str) -> io::Result<ServerConfig> {
    let invalid =
        |e: &dyn std::fmt::Display| io::Error::new(io::ErrorKind::InvalidInput, e.to_string());

    let certs = CertificateDer::pem_slice_iter(cert.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| invalid(&e))?;
    let key = PrivateKeyDer::from_pem_slice(key.as_bytes()).map_err(|e| invalid(&e))?;

    let mut config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(|e| invalid(&e))?
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| invalid(&e))?;
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tls_config_rejects_what_is_not_pem() {
        assert!(tls_config("not a key", "not a certificate").is_err());
    }
}
