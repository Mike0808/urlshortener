pub trait IdProvider {
    fn generate_id(&self) -> String;
}

pub struct NanoIdProvider;

impl IdProvider for NanoIdProvider {
    fn generate_id(&self) -> String {
        nanoid::nanoid!(7)
    }
}

pub struct FakeIdProvider {
    id: String,
}

impl FakeIdProvider {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}

impl IdProvider for FakeIdProvider {
    fn generate_id(&self) -> String {
        self.id.clone()
    }
}
