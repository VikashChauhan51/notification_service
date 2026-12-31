

pub trait Validate {
    fn validate(&self) -> Result<(), ValidationErrors>;
}