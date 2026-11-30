use crate::application::commands::PostPaymentCommand;
use crate::application::ports::unit_of_work::ArcUoW;
use crate::domain::errors::DomainError;

pub struct PostPaymentService {
    uow: ArcUoW,
}

impl PostPaymentService {
    pub fn new(uow: ArcUoW) -> Self {
        Self { uow }
    }

    pub async fn execute(&self, payload: PostPaymentCommand) -> Result<(), DomainError> {
        let _ = payload;
        let mut uow = self.uow.begin().await?;
        // TODO: implement payment posting
        uow.commit().await
    }
}