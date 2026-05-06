fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .type_attribute(".", "#[derive(serde::Serialize, serde::Deserialize)]")
        .build_server(true)
        .compile_protos(
            &[
                "../../../api/auth/v1/auth_service.proto",
                "../../../api/auth/v1/auth_types.proto",
                "../../../api/user/v1/user_service.proto",
                "../../../api/user/v1/user_types.proto",
                "../../../api/ledger/v1/ledger_service.proto",
                "../../../api/ledger/v1/ledger_types.proto",
                "../../../api/wallet/v1/wallet_service.proto",
                "../../../api/wallet/v1/wallet_types.proto",
                "../../../api/transaction/v1/transaction_service.proto",
                "../../../api/transaction/v1/transaction_types.proto",
            ],
            &["../../../api"],
        )?;
    Ok(())
}
