use serde::{Deserialize, Serialize};

use crate::crypto;
use crate::utils;

use super::transaction::Transaction;

/// Đại diện cho một khối (block) trong blockchain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u32,
    pub timestamp: u64,
    pub transactions: Vec<Transaction>,
    pub previous_hash: String,
    pub nonce: u64,
    pub hash: String,
}

impl Block {
    /// Tạo một block mới (chưa có hash và nonce hợp lệ — cần gọi `mine()` sau đó).
    pub fn new(
        index: u32,
        timestamp: u64,
        transactions: Vec<Transaction>,
        previous_hash: String,
    ) -> Self {
        Self {
            index,
            timestamp,
            transactions,
            previous_hash,
            nonce: 0,
            hash: String::new(),
        }
    }

    /// Tính hash SHA256 của block dựa trên toàn bộ dữ liệu bên trong.
    /// Hàm này gom tất cả các trường (trừ hash) thành một chuỗi rồi băm.
    pub fn calculate_hash(&self) -> String {
        let tx_data: Vec<String> = self
            .transactions
            .iter()
            .map(|tx| format!("{}{}{}", tx.sender, tx.receiver, tx.amount))
            .collect();

        let input = format!(
            "{}{}{}{}{}{}",
            self.index,
            self.timestamp,
            tx_data.join(""),
            self.previous_hash,
            self.nonce,
            utils::DIFFICULTY
        );

        crypto::sha256(&input)
    }

    /// Thực hiện Proof of Work: tìm `nonce` sao cho hash bắt đầu bằng `DIFFICULTY` số "0".
    ///
    /// ## Logic Mining (Proof of Work)
    ///
    /// 1. Bắt đầu với `nonce = 0`.
    /// 2. Tính `hash = SHA256(index + timestamp + transactions + previous_hash + nonce + difficulty)`.
    /// 3. Nếu `hash` bắt đầu bằng "0000" (difficulty = 4) → hoàn thành.
    /// 4. Nếu không → tăng `nonce` lên 1 và quay lại bước 2.
    ///
    /// Đây là cơ chế "bằng chứng công việc": để tìm ra nonce hợp lệ,
    /// miner phải tiêu tốn tài nguyên tính toán (CPU). Độ khó càng cao
    /// (nhiều số 0 hơn), thời gian tìm nonce càng lâu.
    pub fn mine(&mut self) {
        let prefix = "0".repeat(utils::DIFFICULTY as usize);

        loop {
            let hash = self.calculate_hash();
            if hash.starts_with(&prefix) {
                self.hash = hash;
                break;
            }
            self.nonce += 1;
        }
    }
}
