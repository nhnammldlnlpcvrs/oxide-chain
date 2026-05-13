use sha2::{Digest, Sha256};

/// Băm một chuỗi đầu vào thành chuỗi hex SHA256.
pub fn sha256(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();
    format!("{:x}", result)
}
