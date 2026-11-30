
#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    contracterror, panic_with_error,
    Address, Env, String,
};

// Trạng thái khoản vay
#[contracttype]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoanStatus {
    Requested,
    Verified,
    Approved,
    Paid,
}

// Thông tin khoản vay
#[contracttype]
#[derive(Clone)]
pub struct Loan {
    pub id: u64,
    pub borrower: Address,
    pub asset_ref: String,
    pub amount: i128,
    pub repaid: i128,
    pub status: LoanStatus,
}

// Các khóa lưu trữ
#[contracttype]
pub enum DataKey {
    Admin,
    University,
    Fund,
    Counter,
    Loan(u64),
}

// Các lỗi
#[contracterror]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Error {
    AlreadyInitialized = 1,
    NotFound = 2,
    InvalidAmount = 3,
    Unauthorized = 4,
    InvalidStatus = 5,
    RepaymentTooLarge = 6,
    Overflow = 7,
}

#[contract]
pub struct StudentLoanContract;

#[contractimpl]
impl StudentLoanContract {

    // 1. Khởi tạo hệ thống
    pub fn initialize(
        env: Env,
        admin: Address,
        university: Address,
        fund: Address,
    ) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic_with_error!(&env, Error::AlreadyInitialized);
        }

        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::University, &university);
        env.storage().instance().set(&DataKey::Fund, &fund);
        env.storage().instance().set(&DataKey::Counter, &0u64);
    }

    // 2. Sinh viên gửi yêu cầu vay
    pub fn request_loan(
        env: Env,
        borrower: Address,
        asset_ref: String,
        amount: i128,
    ) -> u64 {
        borrower.require_auth();

        if amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let counter: u64 = env.storage()
            .instance()
            .get(&DataKey::Counter)
            .unwrap_or(0);

        let id = counter.checked_add(1)
            .unwrap_or_else(|| panic_with_error!(&env, Error::Overflow));

        let loan = Loan {
            id,
            borrower,
            asset_ref,
            amount,
            repaid: 0,
            status: LoanStatus::Requested,
        };

        env.storage().persistent()
            .set(&DataKey::Loan(id), &loan);

        env.storage().instance()
            .set(&DataKey::Counter, &id);

        id
    }

    // 3. Trường đại học xác minh tài sản
    pub fn verify_asset(
        env: Env,
        university: Address,
        loan_id: u64,
    ) {
        university.require_auth();

        let authorized: Address = env.storage()
            .instance()
            .get(&DataKey::University)
            .unwrap();

        if university != authorized {
            panic_with_error!(&env, Error::Unauthorized);
        }

        let mut loan: Loan = env.storage()
            .persistent()
            .get(&DataKey::Loan(loan_id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));

        if loan.status != LoanStatus::Requested {
            panic_with_error!(&env, Error::InvalidStatus);
        }

        loan.status = LoanStatus::Verified;

        env.storage().persistent()
            .set(&DataKey::Loan(loan_id), &loan);
    }

    // 4. Quỹ tín dụng phê duyệt khoản vay
    pub fn approve_loan(
        env: Env,
        fund: Address,
        loan_id: u64,
    ) {
        fund.require_auth();

        let authorized: Address = env.storage()
            .instance()
            .get(&DataKey::Fund)
            .unwrap();

        if fund != authorized {
            panic_with_error!(&env, Error::Unauthorized);
        }

        let mut loan: Loan = env.storage()
            .persistent()
            .get(&DataKey::Loan(loan_id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));

        if loan.status != LoanStatus::Verified {
            panic_with_error!(&env, Error::InvalidStatus);
        }

        loan.status = LoanStatus::Approved;

        env.storage().persistent()
            .set(&DataKey::Loan(loan_id), &loan);
    }

    // 5. Sinh viên thanh toán khoản vay
    pub fn repay(
        env: Env,
        borrower: Address,
        loan_id: u64,
        amount: i128,
    ) {
        borrower.require_auth();

        if amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let mut loan: Loan = env.storage()
            .persistent()
            .get(&DataKey::Loan(loan_id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));

        if loan.borrower != borrower {
            panic_with_error!(&env, Error::Unauthorized);
        }

        if loan.status != LoanStatus::Approved {
            panic_with_error!(&env, Error::InvalidStatus);
        }

        let new_repaid = loan.repaid.checked_add(amount)
            .unwrap_or_else(|| panic_with_error!(&env, Error::Overflow));

        if new_repaid > loan.amount {
            panic_with_error!(&env, Error::RepaymentTooLarge);
        }

        loan.repaid = new_repaid;

        if loan.repaid == loan.amount {
            loan.status = LoanStatus::Paid;
        }

        env.storage().persistent()
            .set(&DataKey::Loan(loan_id), &loan);
    }

    // 6. Tra cứu thông tin khoản vay
    pub fn get_loan(
        env: Env,
        loan_id: u64,
    ) -> Loan {
        env.storage().persistent()
            .get(&DataKey::Loan(loan_id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound))
    }
}

