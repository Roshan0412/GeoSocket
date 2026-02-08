use clap::Parser;

/// Command line arguments to simulate different regions
#[derive(Parser, Debug, Clone)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Name of the region (e.g., us-east, eu-west)
    #[arg(short, long)]
    pub region: String,

    /// Port to run the server on
    #[arg(short, long, default_value_t = 3030)]
    pub port: u16,

    /// Redis connection string
    #[arg(long, default_value = "redis://127.0.0.1:6379")]
    pub redis_url: String,

    /// JWT Secret for authentication
    #[arg(long, default_value = "supersecretkey")]
    pub jwt_secret: String,

    /// Path to TLS Certificate (e.g., cert.pem)
    #[arg(long)]
    pub cert_path: Option<String>,

    /// Path to TLS Key (e.g., key.rsa)
    #[arg(long)]
    pub key_path: Option<String>,
}
