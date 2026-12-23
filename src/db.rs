use crate::models::{
    AlumniHistoryRecord, ProdiRecord, PtnRecord, SchoolRecord, VerificationStatus,
};
use crate::seed_data::{seed_alumni, seed_prodis, seed_ptns, seed_schools};

pub struct LoadedDataset {
    pub schools: Vec<SchoolRecord>,
    pub ptns: Vec<PtnRecord>,
    pub prodis: Vec<ProdiRecord>,
    pub alumni: Vec<AlumniHistoryRecord>,
    pub mongo: Option<MongoService>,
}

#[cfg(feature = "mongodb-atlas")]
mod atlas {
    use std::time::Duration;

    use futures::TryStreamExt;
    use mongodb::{bson::doc, options::ClientOptions, Client, Database};

    use super::LoadedDataset;
    use crate::models::{
        AlumniHistoryRecord, ProdiRecord, PtnRecord, SchoolRecord, VerificationStatus,
    };
    use crate::seed_data::{seed_alumni, seed_prodis, seed_ptns, seed_schools};

    #[derive(Clone)]
    pub struct MongoService {
        db: Database,
    }

    impl MongoService {
        pub async fn connect_from_env() -> Option<Self> {
            let uri = std::env::var("MONGODB_URI").ok()?;
            if uri.trim().is_empty() {
                return None;
            }

            let mut opts = ClientOptions::parse(&uri).await.ok()?;
            opts.connect_timeout = Some(Duration::from_secs(4));
            opts.server_selection_timeout = Some(Duration::from_secs(4));

            let client = Client::with_options(opts).ok()?;
            let db_name = std::env::var("MONGODB_DB")
                .unwrap_or_else(|_| "rasionalisasi-rapor".to_string());
            let db = client.database(&db_name);

            db.run_command(doc! { "ping": 1 }).await.ok()?;
            Some(Self { db })
        }

        pub async fn load_or_seed(&self) -> Result<LoadedDataset, mongodb::error::Error> {
            let schools_col = self.db.collection::<SchoolRecord>("schools");
            let ptns_col = self.db.collection::<PtnRecord>("ptns");
            let prodis_col = self.db.collection::<ProdiRecord>("prodis");
            let alumni_col = self.db.collection::<AlumniHistoryRecord>("alumni_histories");

            if schools_col.estimated_document_count().await? == 0 {
                schools_col.insert_many(seed_schools()).await?;
            }
            if ptns_col.estimated_document_count().await? == 0 {
                ptns_col.insert_many(seed_ptns()).await?;
            }
            if prodis_col.estimated_document_count().await? == 0 {
                prodis_col.insert_many(seed_prodis()).await?;
            }
            if alumni_col.estimated_document_count().await? == 0 {
                alumni_col.insert_many(seed_alumni()).await?;
            }

            let schools = schools_col.find(doc! {}).await?.try_collect().await?;
            let ptns = ptns_col.find(doc! {}).await?.try_collect().await?;
            let prodis = prodis_col.find(doc! {}).await?.try_collect().await?;
            let alumni = alumni_col.find(doc! {}).await?.try_collect().await?;

            Ok(LoadedDataset {
                schools,
                ptns,
                prodis,
                alumni,
                mongo: Some(self.clone()),
            })
        }

        pub async fn insert_alumni(
            &self,
            record: &AlumniHistoryRecord,
        ) -> Result<(), mongodb::error::Error> {
            let col = self.db.collection::<AlumniHistoryRecord>("alumni_histories");
            col.insert_one(record).await?;
            Ok(())
        }

        pub async fn update_alumni_status(
            &self,
            id: &str,
            status: VerificationStatus,
        ) -> Result<(), mongodb::error::Error> {
            let col = self.db.collection::<AlumniHistoryRecord>("alumni_histories");
            let status_bson = mongodb::bson::to_bson(&status)
                .unwrap_or(mongodb::bson::Bson::String("Pending".into()));
            col.update_one(
                doc! { "id": id },
                doc! { "$set": { "verification_status": status_bson } },
            )
            .await?;
            Ok(())
        }
    }
}

#[cfg(not(feature = "mongodb-atlas"))]
mod atlas {
    use crate::models::{AlumniHistoryRecord, VerificationStatus};

    /// Lightweight offline stub used on Android APK / Web builds so no C/OpenSSL/aws-lc cross-compile is needed.
    #[derive(Clone)]
    pub struct MongoService;

    impl MongoService {
        pub async fn insert_alumni(&self, _record: &AlumniHistoryRecord) -> Result<(), ()> {
            Ok(())
        }

        pub async fn update_alumni_status(
            &self,
            _id: &str,
            _status: VerificationStatus,
        ) -> Result<(), ()> {
            Ok(())
        }
    }
}

pub use atlas::MongoService;

pub async fn initialize_dataset() -> LoadedDataset {
    #[cfg(feature = "mongodb-atlas")]
    if let Some(svc) = MongoService::connect_from_env().await {
        if let Ok(loaded) = svc.load_or_seed().await {
            return loaded;
        }
    }

    // Verified local dataset (used automatically on Android Tablet offline mode or when MONGODB_URI is unset)
    LoadedDataset {
        schools: seed_schools(),
        ptns: seed_ptns(),
        prodis: seed_prodis(),
        alumni: seed_alumni(),
        mongo: None,
    }
}
