#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

#[test]
fn test_certificate_flow() {
    let env = Env::default();
    // Tự động giả lập chữ ký xác thực khi chạy test
    env.mock_all_auths();

    let contract_id = env.register(CertificateContract, ());
    let client = CertificateContractClient::new(&env, &contract_id);

    // Tạo 2 địa chỉ ví giả lập: 1 trường học (admin) và 1 học viên (student)
    let admin = Address::generate(&env);
    let student = Address::generate(&env);

    // 1. Khởi tạo Admin
    client.init(&admin);

    // 2. Cấp bằng cho học viên
    let course = String::from_str(&env, "Stellar Soroban Developer");
    let date = String::from_str(&env, "30/11/2026");
    client.issue(&student, &course, &date);

    // 3. Tra cứu lại bằng cấp của học viên
    let result = client.verify(&student).unwrap();
    assert_eq!(result.course_name, course);
    assert_eq!(result.is_valid, true);

    // 4. Thử thu hồi bằng và kiểm tra lại
    client.revoke(&student);
    let revoked_result = client.verify(&student).unwrap();
    assert_eq!(revoked_result.is_valid, false);
}