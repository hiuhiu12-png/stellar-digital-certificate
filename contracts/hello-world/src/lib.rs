#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

// Định nghĩa cấu trúc dữ liệu của một Chứng chỉ số
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Certificate {
    pub course_name: String, // Tên khóa học
    pub issue_date: String,  // Ngày cấp (VD: "30/11/2026")
    pub is_valid: bool,      // Trạng thái còn hiệu lực hay không
}

// Định nghĩa các khóa lưu trữ trên Blockchain
#[contracttype]
pub enum DataKey {
    Admin,              // Lưu địa chỉ ví của tổ chức cấp bằng
    Student(Address),   // Lưu chứng chỉ gắn với từng địa chỉ ví học viên
}

#[contract]
pub struct CertificateContract;

#[contractimpl]
impl CertificateContract {
    // 1. Khởi tạo hợp đồng và chỉ định Admin (người duy nhất được cấp bằng)
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Hop dong da duoc khoi tao Admin truoc do!");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    // 2. Cấp chứng chỉ cho học viên (Bắt buộc phải có chữ ký của Admin)
    pub fn issue(env: Env, student: Address, course_name: String, issue_date: String) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Chua khoi tao Admin!");

        // Xác thực đúng là Admin đang gọi hàm này
        admin.require_auth();

        let cert = Certificate {
            course_name,
            issue_date,
            is_valid: true,
        };

        // Lưu chứng chỉ vào bộ nhớ vĩnh viễn (Persistent Storage)
        env.storage().persistent().set(&DataKey::Student(student), &cert);
    }

    // 3. Tra cứu / Xác minh chứng chỉ của một học viên bất kỳ
    pub fn verify(env: Env, student: Address) -> Option<Certificate> {
        env.storage().persistent().get(&DataKey::Student(student))
    }

    // 4. Thu hồi chứng chỉ (nếu cấp nhầm hoặc vi phạm)
    pub fn revoke(env: Env, student: Address) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Chua khoi tao Admin!");
        admin.require_auth();

        if let Some(mut cert) = env.storage().persistent().get::<_, Certificate>(&DataKey::Student(student.clone())) {
            cert.is_valid = false;
            env.storage().persistent().set(&DataKey::Student(student), &cert);
        }
    }
}

mod test;