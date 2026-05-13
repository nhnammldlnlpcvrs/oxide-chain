/// Độ khó của Proof of Work: hash phải bắt đầu bằng bấy nhiêu số "0".
pub const DIFFICULTY: u32 = 4;

/// Lấy Unix timestamp hiện tại (tính bằng giây) dựa trên system time.
pub fn current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
