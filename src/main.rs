mod blockchain;
mod crypto;
mod storage;
mod utils;

use blockchain::Blockchain;
use clap::{Parser, Subcommand};

/// Mini Blockchain - Công cụ học tập về blockchain fundamentals
#[derive(Parser)]
#[command(name = "oxide-chain")]
#[command(version = "0.1.0")]
#[command(about = "Một blockchain module đơn giản viết bằng Rust")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Thêm giao dịch mới vào danh sách chờ
    Add {
        /// Người gửi
        sender: String,
        /// Người nhận
        receiver: String,
        /// Số tiền
        amount: f64,
    },
    /// Mine pending transactions thành block mới
    Mine,
    /// In ra toàn bộ blockchain
    Print,
    /// Kiểm tra tính toàn vẹn của blockchain
    Validate,
}

fn main() {
    // Khởi tạo blockchain: ưu tiên load từ file, nếu không có thì tạo mới
    let mut blockchain = storage::load_from_file().unwrap_or_else(|| {
        println!("[INIT] Không tìm thấy chain.json — tạo blockchain mới với Genesis Block.");
        Blockchain::new()
    });

    let cli = Cli::parse();

    match cli.command {
        Command::Add {
            sender,
            receiver,
            amount,
        } => {
            blockchain.add_transaction(sender, receiver, amount);
            println!("[OK] Đã thêm giao dịch vào pending.");
            let _ = storage::save_to_file(&blockchain);
        }

        Command::Mine => {
            if blockchain.pending_transactions.is_empty() {
                println!("[INFO] Không có giao dịch pending nào để mine.");
                return;
            }
            let count = blockchain.pending_transactions.len();
            println!("[MINE] Đang mine {} giao dịch...", count);
            let block = blockchain.mine_pending();
            println!(
                "[OK] Block #{} đã được mine thành công! (nonce = {}, hash = {})",
                block.index, block.nonce, block.hash
            );
            let _ = storage::save_to_file(&blockchain);
        }

        Command::Print => {
            println!("\n========== BLOCKCHAIN ==========");
            for block in &blockchain.chain {
                println!(
                    "─────────────────────────────────\n\
                     Block #{}\n\
                     Timestamp    : {}\n\
                     Previous Hash: {}\n\
                     Nonce        : {}\n\
                     Hash         : {}\n\
                     Transactions : {}",
                    block.index,
                    block.timestamp,
                    block.previous_hash,
                    block.nonce,
                    block.hash,
                    block.transactions.len()
                );
                for tx in &block.transactions {
                    println!(
                        "  → {} gửi {} cho {}",
                        tx.sender, tx.amount, tx.receiver
                    );
                }
            }
            println!("─────────────────────────────────");
            if !blockchain.pending_transactions.is_empty() {
                println!(
                    "Pending Transactions: {}",
                    blockchain.pending_transactions.len()
                );
            }
            println!("===================================\n");
        }

        Command::Validate => {
            if blockchain.is_valid() {
                println!("[VALID] Blockchain toàn vẹn; tất cả block đều hợp lệ.");
            }
        }
    }
}
