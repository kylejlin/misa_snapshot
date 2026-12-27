use super::*;

pub trait UpcastIntoTerm {
    type Out;

    fn upcast(self) -> Self::Out;
}

impl UpcastIntoTerm for Term {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        self
    }
}

impl UpcastIntoTerm for SharedDeb {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Deb(self)
    }
}

impl UpcastIntoTerm for SharedUniverse {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Universe(self)
    }
}

impl UpcastIntoTerm for SharedInd {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Ind(self)
    }
}

impl UpcastIntoTerm for SharedVcon {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Vcon(self)
    }
}

impl UpcastIntoTerm for SharedForall {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Forall(self)
    }
}

impl UpcastIntoTerm for SharedFunc {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Func(self)
    }
}

impl UpcastIntoTerm for SharedMatch {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Match(self)
    }
}

impl UpcastIntoTerm for SharedCall {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Call(self)
    }
}

impl UpcastIntoTerm for SharedStub {
    type Out = Term;

    fn upcast(self) -> Self::Out {
        Term::Stub(self)
    }
}

impl UpcastIntoTerm for WeakDebTerm {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Deb(self)
    }
}

impl UpcastIntoTerm for WeakUniverseTerm {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Universe(self)
    }
}

impl UpcastIntoTerm for WeakInd {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Ind(self)
    }
}

impl UpcastIntoTerm for WeakVcon {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Vcon(self)
    }
}

impl UpcastIntoTerm for WeakForall {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Forall(self)
    }
}

impl UpcastIntoTerm for WeakFunc {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Func(self)
    }
}

impl UpcastIntoTerm for WeakMatch {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Match(self)
    }
}

impl UpcastIntoTerm for WeakCall {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Call(self)
    }
}

impl UpcastIntoTerm for WeakStub {
    type Out = WeakTerm;

    fn upcast(self) -> Self::Out {
        WeakTerm::Stub(self)
    }
}
