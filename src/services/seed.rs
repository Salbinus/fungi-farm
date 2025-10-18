use chrono::{NaiveDate, Utc};
use crate::domain::*;
use crate::repo::CatalogRepo;

pub async fn seed_sample<R: CatalogRepo>(repo: &R) -> anyhow::Result<()> {
    // varieties
    let v1 = Variety { id: "VAR1".into(), created_at: Utc::now().naive_utc(), updated_at: Utc::now().naive_utc(), name: "Lion's Mane".into(), description: "Hericium erinaceus".into() };
    let v2 = Variety { id: "VAR2".into(), created_at: Utc::now().naive_utc(), updated_at: Utc::now().naive_utc(), name: "Black Oyster".into(), description: "Black oyster mushroom".into() };
    repo.upsert_variety(&v1).await?;
    repo.upsert_variety(&v2).await?;

    // livestock
    let ls1 = Livestock { id: "LS1".into(), created_at: Utc::now().naive_utc(), updated_at: Utc::now().naive_utc(), species: "Lion's Mane".into(), quantity: 25 };
    let ls2 = Livestock { id: "LS2".into(), created_at: Utc::now().naive_utc(), updated_at: Utc::now().naive_utc(), species: "Black Oyster".into(), quantity: 200 };
    repo.upsert_livestock(&ls1).await?;
    repo.upsert_livestock(&ls2).await?;

    // materials
    let m1 = Material { id: "MAT1".into(), created_at: Utc::now().naive_utc(), updated_at: Utc::now().naive_utc(), name: "Grain".into(), unit: "kg".into(), quantity_in_stock: 500.0 };
    let m2 = Material { id: "MAT2".into(), created_at: Utc::now().naive_utc(), updated_at: Utc::now().naive_utc(), name: "Straw".into(), unit: "kg".into(), quantity_in_stock: 120.0 };
    repo.upsert_material(&m1).await?;
    repo.upsert_material(&m2).await?;

    // orders
    let o1 = Order {
        id: "ORD1".into(),
        created_at: Utc::now().naive_utc(),
        updated_at: Utc::now().naive_utc(),
        variety: "VAR1".into(),
        quantity_in_kg: 20.0,
        delivery_date: NaiveDate::from_ymd_opt(2025, 11, 17).unwrap(),
        price_in_euro: 200.0,
    };
    let o2 = Order {
        id: "ORD2".into(),
        created_at: Utc::now().naive_utc(),
        updated_at: Utc::now().naive_utc(),
        variety: "VAR2".into(),
        quantity_in_kg: 15.0,
        delivery_date: NaiveDate::from_ymd_opt(2025, 11, 25).unwrap(),
        price_in_euro: 120.0,
    };
    repo.upsert_order(&o1).await?;
    repo.upsert_order(&o2).await?;

    Ok(())
}
