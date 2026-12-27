use super::*;

#[derive(Clone, PartialEq, Eq)]
pub struct Shared<T> {
    rc: Rc<T>,
}

impl<T> Shared<T> {
    pub fn new(value: T) -> Self {
        Self { rc: Rc::new(value) }
    }

    pub fn downgrade(shared: &Self) -> WeakShared<T> {
        WeakShared {
            weak: Rc::downgrade(&shared.rc),
        }
    }
}

impl<T> Debug for Shared<T>
where
    T: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.rc, f)
    }
}

impl<T> Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.rc
    }
}

#[derive(Clone)]
pub struct WeakShared<T> {
    weak: std::rc::Weak<T>,
}

impl<T> WeakShared<T> {
    pub fn upgrade(&self) -> Option<Shared<T>> {
        Some(Shared {
            rc: self.weak.upgrade()?,
        })
    }
}
