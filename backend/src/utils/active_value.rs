use sea_orm::{ActiveValue, NotSet, Set, Value};

pub fn non_default<T: Default + PartialEq + Into<Value>>(value: T) -> ActiveValue<T> {
    if value == T::default() {
        NotSet
    } else {
        Set(value)
    }
}
