//! What the translated game expects from Java: nullable references, arrays, strings and a little of java.util.
//!
//! The game is single threaded. `J` is therefore an unsynchronised cell that may live in a `static`; nothing here may
//! be touched from more than one thread.

use std::any::Any;
use std::cell::UnsafeCell;
use std::ops::{AddAssign, Deref, SubAssign};
#[cfg(not(target_arch = "wasm32"))]
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

mod gfx;
mod host;
mod text;
pub use gfx::*;
pub use host::*;
pub use text::*;

/// Runs a Java `try` body; `Err` means it threw.
#[cfg(not(target_arch = "wasm32"))]
pub fn attempt<R>(f: impl FnOnce() -> R) -> Result<R, ()> {
    TRIES.with(|t| t.set(t.get() + 1));
    let result = catch_unwind(AssertUnwindSafe(f)).map_err(|_| ());
    TRIES.with(|t| t.set(t.get() - 1));
    result
}
#[cfg(not(target_arch = "wasm32"))]
thread_local!(static TRIES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });

/// Reports panics, except for the exceptions that the game catches itself.
#[cfg(not(target_arch = "wasm32"))]
pub fn on_crash(report: impl Fn(&str) + Send + Sync + 'static) {
    std::panic::set_hook(Box::new(move |info| {
        if TRIES.with(|t| t.get()) == 0 {
            report(&info.to_string());
        }
    }));
}

/// Stable Rust cannot unwind on WebAssembly, so a Java exception is a trap there. The body is called through
/// JavaScript, which catches the trap, restores the stack pointer and reports it. Locals of the abandoned frames leak.
#[cfg(target_arch = "wasm32")]
pub fn attempt<R>(f: impl FnOnce() -> R) -> Result<R, ()> {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn try_call(call: extern "C" fn(*mut u8), data: *mut u8) -> i32;
    }
    struct Slot<F, R>(Option<F>, Option<R>);
    extern "C" fn call<F: FnOnce() -> R, R>(p: *mut u8) {
        let s = unsafe { &mut *(p as *mut Slot<F, R>) };
        s.1 = s.0.take().map(|f| f());
    }
    fn caller<F: FnOnce() -> R, R>(_: &Slot<F, R>) -> extern "C" fn(*mut u8) {
        call::<F, R>
    }
    let mut slot = Slot(Some(f), None);
    let c = caller(&slot);
    match unsafe { try_call(c, &mut slot as *mut _ as *mut u8) } {
        0 => slot.1.ok_or(()),
        _ => Err(()),
    }
}

// ---- cells ----------------------------------------------------------------------------------------------------------

/// A Java variable: a static or instance field, or an array element.
#[derive(Default)]
#[repr(transparent)]
pub struct J<T>(UnsafeCell<T>);

unsafe impl<T> Sync for J<T> {}

impl<T: Clone> J<T> {
    pub const fn new(v: T) -> Self {
        J(UnsafeCell::new(v))
    }
    #[inline(always)]
    pub fn get(&self) -> T {
        // Sound because no reference to the content ever leaves this type's methods while it is being replaced.
        unsafe { (*self.0.get()).clone() }
    }
    #[inline(always)]
    pub fn set(&self, v: T) {
        let old = unsafe { std::mem::replace(&mut *self.0.get(), v) };
        drop(old);
    }
    /// Assignment used as an expression.
    #[inline(always)]
    pub fn assign(&self, v: T) -> T {
        self.set(v.clone());
        v
    }
}

pub trait One: Copy + AddAssign + SubAssign {
    const ONE: Self;
}
macro_rules! one { ($($t:ty)*) => { $(impl One for $t { const ONE: Self = 1; })* } }
one!(i8 i16 i32 i64 u16);

#[inline(always)]
pub fn post_inc<T: One>(v: &mut T) -> T {
    let old = *v;
    *v += T::ONE;
    old
}
#[inline(always)]
pub fn post_dec<T: One>(v: &mut T) -> T {
    let old = *v;
    *v -= T::ONE;
    old
}
#[inline(always)]
pub fn pre_inc<T: One>(v: &mut T) -> T {
    *v += T::ONE;
    *v
}
#[inline(always)]
pub fn pre_dec<T: One>(v: &mut T) -> T {
    *v -= T::ONE;
    *v
}

impl<T: One> J<T> {
    #[inline(always)]
    pub fn inc(&self) {
        self.pre_inc();
    }
    #[inline(always)]
    pub fn dec(&self) {
        self.pre_dec();
    }
    #[inline(always)]
    pub fn post_inc(&self) -> T {
        post_inc(unsafe { &mut *self.0.get() })
    }
    #[inline(always)]
    pub fn post_dec(&self) -> T {
        post_dec(unsafe { &mut *self.0.get() })
    }
    #[inline(always)]
    pub fn pre_inc(&self) -> T {
        pre_inc(unsafe { &mut *self.0.get() })
    }
    #[inline(always)]
    pub fn pre_dec(&self) -> T {
        pre_dec(unsafe { &mut *self.0.get() })
    }
}

// ---- arrays ---------------------------------------------------------------------------------------------------------

/// A Java array reference: nullable, shared, fixed length, bounds checked.
pub struct Arr<T>(Option<Rc<[J<T>]>>);

impl<T> Clone for Arr<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        Arr(self.0.clone())
    }
}
impl<T> Default for Arr<T> {
    fn default() -> Self {
        Self::NULL
    }
}

#[cold]
#[inline(never)]
fn null_pointer() -> ! {
    panic!("NullPointerException")
}
#[cold]
#[inline(never)]
fn out_of_bounds(i: i32, len: usize) -> ! {
    panic!("ArrayIndexOutOfBoundsException: {i} of {len}")
}

impl<T> Arr<T> {
    pub const NULL: Self = Arr(None);
    #[inline(always)]
    fn cells(&self) -> &[J<T>] {
        match &self.0 {
            Some(a) => a,
            None => null_pointer(),
        }
    }
    #[inline(always)]
    fn cell(&self, i: i32) -> &J<T> {
        let c = self.cells();
        match c.get(i as usize) {
            Some(v) => v,
            None => out_of_bounds(i, c.len()),
        }
    }
    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    #[inline(always)]
    pub fn len(&self) -> i32 {
        self.cells().len() as i32
    }
    pub fn same(&self, o: &Self) -> bool {
        self.id() == o.id()
    }
}

impl<T: Clone> Arr<T> {
    pub fn of(v: Vec<T>) -> Self {
        Arr(Some(v.into_iter().map(J::new).collect()))
    }
    pub fn fill(n: i32, mut f: impl FnMut() -> T) -> Self {
        if n < 0 {
            panic!("NegativeArraySizeException");
        }
        Arr(Some((0..n).map(|_| J::new(f())).collect()))
    }
    pub fn new(n: i32) -> Self
    where
        T: Default,
    {
        Self::fill(n, T::default)
    }
    #[inline(always)]
    pub fn at(&self, i: i32) -> T {
        self.cell(i).get()
    }
    #[inline(always)]
    pub fn put(&self, i: i32, v: T) {
        self.cell(i).set(v)
    }
    #[inline(always)]
    pub fn assign(&self, i: i32, v: T) -> T {
        self.cell(i).assign(v)
    }
    pub fn to_vec(&self) -> Vec<T> {
        self.cells().iter().map(J::get).collect()
    }
}

macro_rules! at_ops { ($($n:ident $f:ident $r:ty;)*) => {
    impl<T: One> Arr<T> { $(#[inline(always)] pub fn $n(&self, i: i32) -> $r { self.cell(i).$f() })* }
    impl<T: One> J<Arr<T>> { $(#[inline(always)] pub fn $n(&self, i: i32) -> $r { self.arr().$n(i) })* }
} }
at_ops! { inc_at pre_inc T; dec_at pre_dec T; post_inc_at post_inc T; post_dec_at post_dec T; pre_inc_at pre_inc T; pre_dec_at pre_dec T; }

/// Array fields can be indexed directly, without cloning the reference first.
impl<T: Clone> J<Arr<T>> {
    #[inline(always)]
    fn arr(&self) -> &Arr<T> {
        unsafe { &*self.0.get() }
    }
    #[inline(always)]
    pub fn at(&self, i: i32) -> T {
        self.arr().at(i)
    }
    #[inline(always)]
    pub fn put(&self, i: i32, v: T) {
        let a = self.arr().cell(i);
        a.set(v)
    }
    #[inline(always)]
    pub fn len(&self) -> i32 {
        self.arr().len()
    }
}

pub fn arraycopy<T: Clone>(src: &Arr<T>, from: i32, dst: &Arr<T>, to: i32, n: i32) {
    let (s, d) = (src.cells(), dst.cells());
    if from < 0 || to < 0 || n < 0 || (from + n) as usize > s.len() || (to + n) as usize > d.len() {
        out_of_bounds(from.max(to) + n, s.len().min(d.len()));
    }
    let (f, t) = (from as usize, to as usize);
    if src.same(dst) && t > f {
        for i in (0..n as usize).rev() {
            d[t + i].set(s[f + i].get());
        }
    } else {
        for i in 0..n as usize {
            d[t + i].set(s[f + i].get());
        }
    }
}

/// System.arraycopy on arrays only known as Object.
pub fn arraycopy_object(src: &Object, from: i32, dst: &Object, to: i32, n: i32) {
    macro_rules! try_as { ($($t:ty)*) => { $(if let (Some(s), Some(d)) = (src.get::<Arr<$t>>(), dst.get::<Arr<$t>>()) { return arraycopy(&s, from, &d, to, n) })* } }
    try_as!(i8 i16 i32);
    panic!("ArrayStoreException")
}

// ---- objects --------------------------------------------------------------------------------------------------------

/// A nullable shared reference to a Java object.
pub struct Ref<T>(Option<Rc<T>>);

impl<T> Clone for Ref<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        Ref(self.0.clone())
    }
}
impl<T> Default for Ref<T> {
    fn default() -> Self {
        Self::NULL
    }
}
impl<T> Deref for Ref<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        match &self.0 {
            Some(v) => v,
            None => null_pointer(),
        }
    }
}
impl<T> Ref<T> {
    pub const NULL: Self = Ref(None);
    pub fn from(v: T) -> Self {
        Ref(Some(Rc::new(v)))
    }
    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.is_none()
    }
    #[inline(always)]
    pub fn same(&self, o: &Self) -> bool {
        self.id() == o.id()
    }
}

/// Identity of a reference; 0 is null.
pub trait Identity {
    fn id(&self) -> usize;
}
impl<T> Identity for Ref<T> {
    #[inline(always)]
    fn id(&self) -> usize {
        self.0.as_ref().map_or(0, |r| Rc::as_ptr(r) as *const u8 as usize)
    }
}
impl<T> Identity for Arr<T> {
    fn id(&self) -> usize {
        self.0.as_ref().map_or(0, |r| Rc::as_ptr(r) as *const u8 as usize)
    }
}

/// java.lang.Object: any reference, cast back with `cast`.
#[derive(Clone, Default)]
pub struct Object {
    value: Option<Rc<dyn Any>>,
    id: usize,
}
impl Object {
    pub const NULL: Self = Object { value: None, id: 0 };
    pub fn is_null(&self) -> bool {
        self.value.is_none()
    }
    pub fn cast<T: FromObject>(&self) -> T {
        T::from_object(self)
    }
    fn get<T: Clone + Default + 'static>(&self) -> Option<T> {
        match &self.value {
            None => Some(T::default()),
            Some(v) => v.downcast_ref::<T>().cloned(),
        }
    }
    /// equals(): Integers by value, everything else by identity.
    pub fn equals(&self, o: Object) -> bool {
        if let (Some(a), Some(b)) = (&self.value, &o.value) {
            if let (Some(a), Some(b)) = (a.downcast_ref::<Integer>(), b.downcast_ref::<Integer>()) {
                return a.int_value() == b.int_value();
            }
        }
        self.id == o.id
    }
}

fn boxed<T: Identity + 'static>(v: T) -> Object {
    let id = v.id();
    if id == 0 {
        return Object::NULL;
    }
    Object { value: Some(Rc::new(v)), id }
}
impl<T: 'static> From<Ref<T>> for Object {
    fn from(v: Ref<T>) -> Self {
        boxed(v)
    }
}
impl<T: 'static> From<Arr<T>> for Object {
    fn from(v: Arr<T>) -> Self {
        boxed(v)
    }
}

pub trait FromObject: Sized {
    fn from_object(o: &Object) -> Self;
}
fn class_cast() -> ! {
    panic!("ClassCastException")
}
impl<T: 'static> FromObject for Ref<T> {
    fn from_object(o: &Object) -> Self {
        o.get().unwrap_or_else(|| class_cast())
    }
}
macro_rules! prim_arrays { ($($t:ty)*) => { $(impl FromObject for Arr<$t> {
    fn from_object(o: &Object) -> Self { o.get().unwrap_or_else(|| class_cast()) }
})* } }
prim_arrays!(i8 i16 i32);
/// The resource reader fills `Object[]` with rows; a cast to a typed array converts them.
impl<T: FromObject + Clone + 'static> FromObject for Arr<Arr<T>>
where
    Arr<T>: FromObject,
{
    fn from_object(o: &Object) -> Self {
        if let Some(a) = o.get::<Self>() {
            return a;
        }
        match o.get::<Arr<Object>>() {
            Some(rows) => Arr::of(rows.to_vec().iter().map(|r| r.cast()).collect()),
            None => class_cast(),
        }
    }
}
impl FromObject for Arr<Object> {
    fn from_object(o: &Object) -> Self {
        o.get::<Self>().or_else(|| o.get::<Arr<Arr<i32>>>().map(|a| a.to_objects())).unwrap_or_else(|| class_cast())
    }
}
impl FromObject for i8 {
    fn from_object(_: &Object) -> Self {
        class_cast()
    }
}
impl FromObject for i16 {
    fn from_object(_: &Object) -> Self {
        class_cast()
    }
}
impl FromObject for i32 {
    fn from_object(_: &Object) -> Self {
        class_cast()
    }
}
impl<T> Arr<Arr<T>> {
    /// `(Object[]) new T[n][]`
    pub fn cast<U: From<ObjectRows>>(&self) -> U {
        U::from(ObjectRows(self.len()))
    }
}
impl<T: Clone + Into<Object>> Arr<T> {
    /// `(Object[]) array`; a copy, which is enough because the game only reads through it.
    pub fn to_objects(&self) -> Arr<Object> {
        if self.is_null() {
            Arr::NULL
        } else {
            Arr::of(self.to_vec().into_iter().map(Into::into).collect())
        }
    }
}
pub struct ObjectRows(i32);
impl From<ObjectRows> for Arr<Object> {
    fn from(n: ObjectRows) -> Self {
        Arr::new(n.0)
    }
}

pub struct IntBox(i32);
pub type Integer = Ref<IntBox>;
impl Ref<IntBox> {
    pub fn new_1(v: i32) -> Self {
        Ref::from(IntBox(v))
    }
    pub fn int_value(&self) -> i32 {
        self.0.as_ref().map_or_else(|| null_pointer(), |v| v.0)
    }
    pub fn byte_value(&self) -> i8 {
        self.int_value() as i8
    }
}

/// java.util.Hashtable; the game's tables hold a few dozen entries at most.
#[derive(Default)]
pub struct Table(UnsafeCell<Vec<(Object, Object)>>);
pub type Hashtable = Ref<Table>;
impl Ref<Table> {
    pub fn new_0() -> Self {
        Ref::from(Table::default())
    }
    #[allow(clippy::mut_from_ref)]
    fn rows(&self) -> &mut Vec<(Object, Object)> {
        unsafe { &mut *(**self).0.get() }
    }
    pub fn get(&self, k: Object) -> Object {
        self.rows().iter().find(|r| r.0.equals(k.clone())).map_or(Object::NULL, |r| r.1.clone())
    }
    pub fn put(&self, k: impl Into<Object>, v: impl Into<Object>) -> Object {
        let (k, v) = (k.into(), v.into());
        let old = self.remove(k.clone());
        self.rows().push((k, v));
        old
    }
    pub fn remove(&self, k: Object) -> Object {
        match self.rows().iter().position(|r| r.0.equals(k.clone())) {
            Some(i) => self.rows().remove(i).1,
            None => Object::NULL,
        }
    }
    pub fn clear(&self) {
        self.rows().clear()
    }
}

/// java.util.Random, bit for bit.
pub struct Lcg(J<i64>);
pub type Random = Ref<Lcg>;
impl Ref<Lcg> {
    pub fn new_1(seed: i64) -> Self {
        let r = Ref::from(Lcg(J::new(0)));
        r.set_seed(seed);
        r
    }
    pub fn set_seed(&self, seed: i64) {
        (**self).0.set((seed ^ 0x5DEECE66D) & ((1 << 48) - 1));
    }
    pub fn next_int_0(&self) -> i32 {
        let s = ((**self).0.get().wrapping_mul(0x5DEECE66D) + 0xB) & ((1 << 48) - 1);
        (**self).0.set(s);
        (s >> 16) as i32
    }
}
