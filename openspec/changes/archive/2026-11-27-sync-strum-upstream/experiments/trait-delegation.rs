// Isolated OpenSpec experiment. It is intentionally outside the published crates.
macro_rules! delegate {
    (impl ($interface:path) for $wrapper:ident $variants:tt { $($methods:tt)* }) => {
        impl $interface for $wrapper {
            delegate!(@methods ($interface) $variants, $($methods)*);
        }
    };
    (@methods ($interface:path) $variants:tt,) => {};
    (@methods ($interface:path) $variants:tt,
        fn $method:ident(&$this:ident $(, $arg:ident : $ty:ty)*) -> $result:ty;
        $($rest:tt)*) => {
        fn $method(&$this $(, $arg: $ty)*) -> $result {
            delegate!(@dispatch ($interface) $variants $this $method ($($arg),*))
        }
        delegate!(@methods ($interface) $variants, $($rest)*);
    };
    (@methods ($interface:path) $variants:tt,
        fn $method:ident(&mut $this:ident $(, $arg:ident : $ty:ty)*) -> $result:ty;
        $($rest:tt)*) => {
        fn $method(&mut $this $(, $arg: $ty)*) -> $result {
            delegate!(@dispatch ($interface) $variants $this $method ($($arg),*))
        }
        delegate!(@methods ($interface) $variants, $($rest)*);
    };
    (@dispatch ($interface:path) ($($variant:ident),+) $this:ident $method:ident $args:tt) => {
        match $this {
            $( Self::$variant(inner) => delegate!(@call ($interface) $method inner $args), )+
        }
    };
    (@call ($interface:path) $method:ident $inner:ident ($($arg:ident),*)) => {
        <_ as $interface>::$method($inner $(, $arg)*)
    };
}

trait Counter {
    fn read(&self) -> u32;
    fn add(&mut self, amount: u32) -> u32;
}

struct Memory(u32);
struct Buffered(u32);

impl Counter for Memory {
    fn read(&self) -> u32 {
        self.0
    }
    fn add(&mut self, amount: u32) -> u32 {
        self.0 += amount;
        self.0
    }
}

impl Counter for Buffered {
    fn read(&self) -> u32 {
        self.0
    }
    fn add(&mut self, amount: u32) -> u32 {
        self.0 = self.0.saturating_add(amount);
        self.0
    }
}

#[cfg(not(invalid_inner))]
type Secondary = Buffered;
#[cfg(invalid_inner)]
type Secondary = u32;

enum Backend {
    Memory(Memory),
    Buffered(Secondary),
}

delegate! {
    impl (Counter) for Backend (Memory, Buffered) {
        fn read(&self) -> u32;
        fn add(&mut self, amount: u32) -> u32;
    }
}

#[test]
fn forwards_shared_and_mutable_calls_to_both_implementations() {
    let mut memory = Backend::Memory(Memory(3));
    let mut buffered = Backend::Buffered(Buffered(u32::MAX - 1));

    assert_eq!(memory.read(), 3);
    assert_eq!(memory.add(5), 8);
    assert_eq!(memory.read(), 8);
    assert_eq!(buffered.read(), u32::MAX - 1);
    assert_eq!(buffered.add(5), u32::MAX);
    assert_eq!(buffered.read(), u32::MAX);
}
