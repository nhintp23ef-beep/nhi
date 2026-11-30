<!-- # Student Loan Smart Contract (Soroban)

Smart contract quản lý quy trình vay vốn và trả nợ cho sinh viên trên mạng **Stellar (Soroban)**, gồm các trạng thái `Requested`, `Verified`, `Approved`, `Paid`.

## Thông tin triển khai (Testnet)

* **Contract ID:** `<CB4EKSK6VLFHKBP5DEXI4U4WPXWUKWO4SHD2QQPP6ADQHEDTUMTH7QE3>`
* **Deployer (`student`):** `GDQUCRQVHDOALYXT2PGUTMNF45E4KI7UP4AUEXDIO3BQSOZBVZCFGSPJ`
* **Network:** `testnet`

## Minh chứng trên Stellar Expert

![Stellar Expert](image.png)

## Các hàm chính của hợp đồng

* `initialize(admin, university, fund)` — Khởi tạo vai trò quản trị, trường đại học, quỹ tín dụng và bộ đếm khoản vay.
* `request_loan(borrower, asset_ref, amount)` — Sinh viên tạo yêu cầu vay mới (`Requested`).
* `verify_asset(university, loan_id)` — Trường đại học xác minh tài sản (`Verified`).
* `approve_loan(fund, loan_id)` — Quỹ tín dụng phê duyệt khoản vay (`Approved`).
* `repay(borrower, loan_id, amount)` — Sinh viên thanh toán một phần hoặc toàn bộ (`Paid` khi trả đủ).
* `get_loan(loan_id)` — Tra cứu thông tin và trạng thái khoản vay. -->
# <Project name>

## Project Title
<Project name>

## Project Description
<What the contract does, in 3 to 5 sentences.>

## Project Vision
<The bigger goal: who it helps and what changes for them.>

## Key Features
- **<Feature>:** <what it does and who can call it>
- **<Feature>:** <...>

## Usage Instructions
1. <First function to call and why>
2. <...>

## Future Scope
- <What you would add next>

## Technology Stack
- Rust and soroban-sdk
- Stellar testnet
- Stellar CLI

## Contract Detail
Contract ID: <CB4EKSK6VLFHKBP5DEXI4U4WPXWUKWO4SHD2QQPP6ADQHEDTUMTH7QE3>
Deployer: <GDQUCRQVHDOALYXT2PGUTMNF45E4KI7UP4AUEXDIO3BQSOZBVZCFGSPJ>
![Contract on Stellar Expert](image.png)
