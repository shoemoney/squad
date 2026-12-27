//! Native TLS for `-w all`: rustls with the ring provider, no C toolchain needed.
use std::{path::Path, sync::Arc};
use tokio_rustls::{
    TlsAcceptor,
    rustls::pki_types::{CertificateDer, PrivateKeyDer},
};

/// The certificate chain in a PEM file.
pub(super) fn load_certs(cert: &Path) -> Result<Vec<CertificateDer<'static>>, String> {
    let cert_bytes = std::fs::read(cert)
        .map_err(|_| format!("cannot read the certificate {}", cert.display()))?;
    let chain: Vec<_> = rustls_pemfile::certs(&mut cert_bytes.as_slice())
        .collect::<Result<_, _>>()
        .map_err(|_| format!("{} is not a valid PEM certificate", cert.display()))?;
    if chain.is_empty() {
        return Err(format!("{} holds no certificate", cert.display()));
    }
    Ok(chain)
}

/// The private key in a PEM file.
pub(super) fn load_key(key: &Path) -> Result<PrivateKeyDer<'static>, String> {
    let key_bytes =
        std::fs::read(key).map_err(|_| format!("cannot read the private key {}", key.display()))?;
    let private = rustls_pemfile::private_key(&mut key_bytes.as_slice())
        .map_err(|_| format!("{} is not a valid PEM private key", key.display()))?
        .ok_or_else(|| format!("{} holds no private key", key.display()))?;
    Ok(private)
}

/// Read the certificate chain and private key and build the server configuration.
pub fn load_tls_config(cert: &Path, key: &Path) -> Result<Arc<rustls::ServerConfig>, String> {
    let chain = load_certs(cert)?;
    let private = load_key(key)?;
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("TLS setup failed: {e}"))?
        .with_no_client_auth()
        .with_single_cert(chain, private)
        .map_err(|e| format!("the certificate and key do not work together: {e}"))?;
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Arc::new(config))
}

pub fn acceptor(config: Arc<rustls::ServerConfig>) -> TlsAcceptor {
    TlsAcceptor::from(config)
}
