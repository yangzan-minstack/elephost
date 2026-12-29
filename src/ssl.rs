use anyhow::{Context, Result};
use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, KeyPair};
use rustls::ServerConfig;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub fn ensure_local_ca(ssl_dir: &Path) -> Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(ssl_dir)?;
    let ca_cert_path = ssl_dir.join("elephost-ca.crt");
    let ca_key_path = ssl_dir.join("elephost-ca.key");

    if ca_cert_path.exists() && ca_key_path.exists() {
        return Ok((ca_cert_path, ca_key_path));
    }

    let mut params = CertificateParams::default();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params
        .distinguished_name
        .push(DnType::CommonName, "Elephost Local Development CA");
    params
        .distinguished_name
        .push(DnType::OrganizationName, "Elephost");

    let key_pair = KeyPair::generate()?;
    let cert = params.self_signed(&key_pair)?;

    std::fs::write(&ca_cert_path, cert.pem())?;
    std::fs::write(&ca_key_path, key_pair.serialize_pem())?;

    Ok((ca_cert_path, ca_key_path))
}

pub fn generate_domain_cert(ssl_dir: &Path, domain: &str) -> Result<(PathBuf, PathBuf)> {
    let (ca_cert_path, ca_key_path) = ensure_local_ca(ssl_dir)?;

    let safe_name = domain.replace(['*', ':'], "_");
    let cert_path = ssl_dir.join(format!("{safe_name}.crt"));
    let key_path = ssl_dir.join(format!("{safe_name}.key"));

    if cert_path.exists() && key_path.exists() {
        return Ok((cert_path, key_path));
    }

    let ca_key_pem = std::fs::read_to_string(&ca_key_path)?;
    let ca_key = KeyPair::from_pem(&ca_key_pem)?;

    let mut ca_params = CertificateParams::default();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "Elephost Local Development CA");
    ca_params
        .distinguished_name
        .push(DnType::OrganizationName, "Elephost");
    let ca_cert = ca_params.self_signed(&ca_key)?;
    let _ = ca_cert_path;

    let mut params = CertificateParams::new(vec![
        domain.to_string(),
        "localhost".to_string(),
        "127.0.0.1".to_string(),
    ])?;
    params
        .distinguished_name
        .push(DnType::CommonName, domain);

    let key_pair = KeyPair::generate()?;
    let cert = params.signed_by(&key_pair, &ca_cert, &ca_key)?;

    std::fs::write(&cert_path, cert.pem())?;
    std::fs::write(&key_path, key_pair.serialize_pem())?;

    Ok((cert_path, key_path))
}

pub fn load_tls_config(cert_path: &Path, key_path: &Path) -> Result<Arc<ServerConfig>> {
    let cert_file = std::fs::File::open(cert_path)
        .with_context(|| format!("Cannot open cert {}", cert_path.display()))?;
    let key_file = std::fs::File::open(key_path)
        .with_context(|| format!("Cannot open key {}", key_path.display()))?;

    let certs: Vec<_> = rustls_pemfile::certs(&mut BufReader::new(cert_file))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let key = rustls_pemfile::private_key(&mut BufReader::new(key_file))?
        .context("No private key found in PEM file")?;

    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(certs, key)?;

    Ok(Arc::new(config))
}
