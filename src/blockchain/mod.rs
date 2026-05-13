pub mod block;
pub mod transaction;

use block::Block;
use serde::{Deserialize, Serialize};
use transaction::Transaction;

use crate::utils;

/// Quản lý toàn bộ blockchain: danh sách block và giao dịch đang chờ.
#[derive(Debug, Serialize, Deserialize)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub pending_transactions: Vec<Transaction>,
}

impl Blockchain {
    /// Khởi tạo blockchain mới với một Genesis Block.
    ///
    /// Genesis Block là block đầu tiên, có index = 0, previous_hash = "0",
    /// không chứa giao dịch nào, và được mine ngay khi tạo.
    pub fn new() -> Self {
        let mut blockchain = Self {
            chain: Vec::new(),
            pending_transactions: Vec::new(),
        };

        let mut genesis = Block::new(
            0,
            utils::current_timestamp(),
            vec![],
            String::from("0"),
        );
        genesis.mine();

        blockchain.chain.push(genesis);
        blockchain
    }

    /// Thêm một giao dịch vào danh sách chờ (pending).
    pub fn add_transaction(&mut self, sender: String, receiver: String, amount: f64) {
        let tx = Transaction::new(sender, receiver, amount);
        self.pending_transactions.push(tx);
    }

    /// Mine toàn bộ pending transactions thành một block mới.
    ///
    /// Quy trình:
    /// 1. Lấy hash của block cuối cùng làm `previous_hash`.
    /// 2. Tạo block mới với tất cả pending transactions.
    /// 3. Thực hiện Proof of Work (`mine()`) để tìm nonce hợp lệ.
    /// 4. Đẩy block vào chain và xóa pending transactions.
    pub fn mine_pending(&mut self) -> &Block {
        let previous_hash = self.chain.last().unwrap().hash.clone();
        let index = self.chain.len() as u32;

        let txs = std::mem::take(&mut self.pending_transactions);
        let mut block = Block::new(index, utils::current_timestamp(), txs, previous_hash);
        block.mine();

        self.chain.push(block);
        self.chain.last().unwrap()
    }

    /// Kiểm tra tính toàn vẹn của toàn bộ blockchain.
    ///
    /// ## Logic Validation
    ///
    /// Duyệt từng block (bắt đầu từ index 1, vì genesis đã được xác thực ngầm):
    ///
    /// 1. **Kiểm tra hash của block hiện tại**: tính lại hash từ dữ liệu block,
    ///    nếu không khớp với `block.hash` → dữ liệu đã bị chỉnh sửa (tampered).
    ///
    /// 2. **Kiểm tra previous_hash**: so sánh `block.previous_hash` với hash
    ///    thực tế của block trước đó. Nếu không khớp → chain bị đứt (broken link).
    ///
    /// 3. **Kiểm tra Proof of Work**: hash phải bắt đầu bằng đủ số "0"
    ///    tương ứng với difficulty. Nếu không → block chưa được mine hợp lệ.
    ///
    /// Nếu tất cả đều đúng, blockchain toàn vẹn.
    pub fn is_valid(&self) -> bool {
        let prefix = "0".repeat(utils::DIFFICULTY as usize);

        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            // (1) Hash của block hiện tại có khớp với dữ liệu không?
            if current.hash != current.calculate_hash() {
                println!(
                    "[INVALID] Block #{} có hash không khớp với dữ liệu.",
                    current.index
                );
                return false;
            }

            // (2) Previous hash có trỏ đúng đến block trước không?
            if current.previous_hash != previous.hash {
                println!(
                    "[INVALID] Block #{} có previous_hash không khớp với hash của Block #{}.",
                    current.index, previous.index
                );
                return false;
            }

            // (3) Hash có thỏa mãn độ khó (Proof of Work) không?
            if !current.hash.starts_with(&prefix) {
                println!(
                    "[INVALID] Block #{} chưa được mine hợp lệ (hash không bắt đầu bằng {}).",
                    current.index, prefix
                );
                return false;
            }
        }

        true
    }
}
