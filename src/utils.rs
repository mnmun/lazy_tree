pub trait AddItem<T> {
    fn add(self, item: T) -> Self;
}

impl<T> AddItem<T> for Vec<T> {
    fn add(mut self, item: T) -> Self {
        self.push(item);
        self
    }
}
