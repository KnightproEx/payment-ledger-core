pub mod auth {
    tonic::include_proto!("auth.v1");
}

pub mod user {
    tonic::include_proto!("user.v1");
}

pub mod ledger {
    tonic::include_proto!("ledger.v1");
}

pub mod wallet {
    tonic::include_proto!("wallet.v1");
}

pub mod transaction {
    tonic::include_proto!("transaction.v1");
}
