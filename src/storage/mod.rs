use crate::blockchain::Blockchain;

const CHAIN_FILE: &str = "chain.json";

/// Lưu blockchain vào file JSON.
pub fn save_to_file(blockchain: &Blockchain) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(blockchain)?;
    std::fs::write(CHAIN_FILE, json)?;
    println!("[OK] Blockchain đã được lưu vào {}.", CHAIN_FILE);
    Ok(())
}

/// Tải blockchain từ file JSON. Trả về `None` nếu file chưa tồn tại.
pub fn load_from_file() -> Option<Blockchain> {
    match std::fs::read_to_string(CHAIN_FILE) {
        Ok(json) => match serde_json::from_str::<Blockchain>(&json) {
            Ok(chain) => {
                println!("[OK] Blockchain đã được tải từ {}.", CHAIN_FILE);
                Some(chain)
            }
            Err(e) => {
                eprintln!("[ERROR] Không thể parse {}: {}", CHAIN_FILE, e);
                None
            }
        },
        Err(_) => None,
    }
}
