//! Market: players sell items to each other for money of the Basics plugin. Listings run for a
//! while, unsold items come back to a box, and the market can take a fee and a tax.
//!
//! `defs` holds the rules and the records; `plugin` is the glue to Pumpkin.
pub mod defs;

/// The state taken out of its mutex, held across awaits by one job at a time and put back on drop.
/// Money moves wait on the Basics plugin: a second deal must not start in the middle.
#[cfg(any(test, target_family = "wasm"))]
pub(crate) struct Taken<T: 'static>(&'static std::sync::Mutex<Option<T>>, Option<T>);

/// `None` while another job holds it (or before the plugin loaded).
#[cfg(any(test, target_family = "wasm"))]
pub(crate) fn take<T>(m: &'static std::sync::Mutex<Option<T>>) -> Option<Taken<T>> {
    let value = m.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()?;
    Some(Taken(m, Some(value)))
}

#[cfg(any(test, target_family = "wasm"))]
impl<T> std::ops::Deref for Taken<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.1.as_ref().expect("held until drop")
    }
}

#[cfg(any(test, target_family = "wasm"))]
impl<T> std::ops::DerefMut for Taken<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.1.as_mut().expect("held until drop")
    }
}

#[cfg(any(test, target_family = "wasm"))]
impl<T> Drop for Taken<T> {
    fn drop(&mut self) {
        *self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = self.1.take();
    }
}

#[cfg(target_family = "wasm")]
mod plugin;

#[cfg(test)]
mod tests {
    #[test]
    fn one_deal_at_a_time() {
        static S: std::sync::Mutex<Option<u32>> = std::sync::Mutex::new(Some(10));
        let mut first = crate::take(&S).unwrap();
        // A click or command arriving while the first waits on Basics finds nothing to spend
        assert!(crate::take(&S).is_none());
        *first -= 10;
        drop(first);
        assert_eq!(*crate::take(&S).unwrap(), 0);
    }
}
