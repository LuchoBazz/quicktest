use std::fmt;

pub struct ExitFailure(anyhow::Error);

impl fmt::Debug for ExitFailure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut chain = self.0.chain();
        if let Some(first) = chain.next() {
            write!(f, "{}", first)?;
        }
        for cause in chain {
            write!(f, "\nInfo: caused by {}", cause)?;
        }
        Ok(())
    }
}

impl<T: Into<anyhow::Error>> From<T> for ExitFailure {
    fn from(error: T) -> Self {
        ExitFailure(error.into())
    }
}
