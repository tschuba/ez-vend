use crate::error::DomainResult;
use crate::models::{Booth, Product, ProductGroup};
use crate::repositories::{BoothRepository, ProductGroupRepository, ProductRepository};

/// Save a new booth together with the groups and products collected for it.
///
/// The booth goes first (so the id is valid), then groups, then products. If
/// any later step fails, everything written for this booth is removed again so
/// no half-created booth is left behind.
pub async fn create_booth_with_products(
    booth_repository: &dyn BoothRepository,
    group_repository: &dyn ProductGroupRepository,
    product_repository: &dyn ProductRepository,
    booth: &Booth,
    groups: &[ProductGroup],
    products: &[Product],
) -> DomainResult<()> {
    booth_repository.save(booth).await?;

    let result = save_products(group_repository, product_repository, groups, products).await;
    if result.is_err() {
        // Best effort: the original error is what the caller needs to see
        let _ = product_repository.delete_by_booth(&booth.id).await;
        let _ = group_repository.delete_by_booth(&booth.id).await;
        let _ = booth_repository.delete(&booth.id).await;
    }
    result
}

async fn save_products(
    group_repository: &dyn ProductGroupRepository,
    product_repository: &dyn ProductRepository,
    groups: &[ProductGroup],
    products: &[Product],
) -> DomainResult<()> {
    for group in groups {
        group_repository.save(group).await?;
    }
    product_repository.save_many(products).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::DomainError;
    use crate::models::{BoothType, FeeConfig, ProductGroupId, ProductId, TailwindColor};
    use crate::test_support::{
        MockBoothRepository, MockProductGroupRepository, MockProductRepository,
    };
    use async_trait::async_trait;
    use chrono::NaiveDate;
    use rust_decimal_macros::dec;

    /// Product repository whose save always fails, to exercise the rollback
    struct FailingProductRepository {
        inner: MockProductRepository,
    }

    #[async_trait(?Send)]
    impl ProductRepository for FailingProductRepository {
        async fn save(&self, _product: &Product) -> DomainResult<()> {
            Err(DomainError::Storage("disk full".to_string()))
        }

        async fn find_by_id(
            &self,
            booth_id: &crate::models::BoothId,
            id: &ProductId,
        ) -> DomainResult<Option<Product>> {
            self.inner.find_by_id(booth_id, id).await
        }

        async fn find_by_booth(
            &self,
            booth_id: &crate::models::BoothId,
        ) -> DomainResult<Vec<Product>> {
            self.inner.find_by_booth(booth_id).await
        }

        async fn find_by_group(
            &self,
            booth_id: &crate::models::BoothId,
            group_id: &ProductGroupId,
        ) -> DomainResult<Vec<Product>> {
            self.inner.find_by_group(booth_id, group_id).await
        }

        async fn delete(
            &self,
            booth_id: &crate::models::BoothId,
            id: &ProductId,
        ) -> DomainResult<()> {
            self.inner.delete(booth_id, id).await
        }

        async fn delete_by_booth(&self, booth_id: &crate::models::BoothId) -> DomainResult<usize> {
            self.inner.delete_by_booth(booth_id).await
        }
    }

    fn direct_sale_booth() -> Booth {
        Booth::new(
            "Draft Market".to_string(),
            NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
            FeeConfig {
                participation_fee: dec!(0),
                sales_fee_percent: dec!(0),
                rounding_step: dec!(0.50),
            },
            BoothType::DirectSale,
            Some(crate::models::VendorId::new("Verein".to_string())),
        )
        .unwrap()
    }

    fn group_and_product(booth: &Booth) -> (ProductGroup, Product) {
        let group = ProductGroup {
            id: ProductGroupId::new(),
            booth_id: booth.id,
            name: "Drinks".to_string(),
            color: TailwindColor::Blue,
            emoji: None,
            sort_order: 0,
        };
        let product = Product {
            id: ProductId::new(),
            booth_id: booth.id,
            product_group_id: group.id,
            name: "Cola".to_string(),
            price: dec!(2.50),
            sort_order: 0,
            initial_stock: None,
        };
        (group, product)
    }

    #[tokio::test]
    async fn saves_booth_groups_and_products_together() {
        let booths = MockBoothRepository::new();
        let groups = MockProductGroupRepository::new();
        let products = MockProductRepository::new();
        let booth = direct_sale_booth();
        let (group, product) = group_and_product(&booth);

        create_booth_with_products(
            &booths,
            &groups,
            &products,
            &booth,
            std::slice::from_ref(&group),
            std::slice::from_ref(&product),
        )
        .await
        .unwrap();

        assert!(booths.find_by_id(&booth.id).await.unwrap().is_some());
        assert_eq!(groups.find_by_booth(&booth.id).await.unwrap(), vec![group]);
        assert_eq!(
            products.find_by_booth(&booth.id).await.unwrap(),
            vec![product]
        );
    }

    #[tokio::test]
    async fn saves_booth_without_products_when_none_collected() {
        let booths = MockBoothRepository::new();
        let groups = MockProductGroupRepository::new();
        let products = MockProductRepository::new();
        let booth = direct_sale_booth();

        create_booth_with_products(&booths, &groups, &products, &booth, &[], &[])
            .await
            .unwrap();

        assert!(booths.find_by_id(&booth.id).await.unwrap().is_some());
        assert!(groups.find_by_booth(&booth.id).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn removes_booth_and_groups_when_saving_products_fails() {
        let booths = MockBoothRepository::new();
        let groups = MockProductGroupRepository::new();
        let products = FailingProductRepository {
            inner: MockProductRepository::new(),
        };
        let booth = direct_sale_booth();
        let (group, product) = group_and_product(&booth);

        let result = create_booth_with_products(
            &booths,
            &groups,
            &products,
            &booth,
            std::slice::from_ref(&group),
            std::slice::from_ref(&product),
        )
        .await;

        assert!(matches!(result, Err(DomainError::Storage(_))));
        assert!(booths.find_by_id(&booth.id).await.unwrap().is_none());
        assert!(groups.find_by_booth(&booth.id).await.unwrap().is_empty());
    }
}
