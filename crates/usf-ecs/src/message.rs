use core::ops::Deref;

/// A typed USF message payload. The wrapper, not `T`, is registered by the ECS.
#[repr(transparent)]
pub struct Message<T>(pub(crate) T);

impl<T> Message<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }
    pub fn into_inner(self) -> T {
        self.0
    }
}
impl<T: Send + Sync + 'static> bevy_ecs::message::Message for Message<T> {}

/// Reads each message once per reader system.
#[derive(bevy_ecs::system::SystemParam)]
pub struct MessageReader<'w, 's, T: Send + Sync + 'static> {
    inner: bevy_ecs::message::MessageReader<'w, 's, Message<T>>,
}
impl<'w, 's, T: Send + Sync + 'static> MessageReader<'w, 's, T> {
    pub fn read(&mut self) -> impl Iterator<Item = &T> + '_ {
        self.inner.read().map(|message| &message.0)
    }
    /// Number of unread messages currently available to this reader.
    pub fn len(&self) -> usize {
        self.inner.len()
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    /// Mark every currently available message as read for this reader.
    pub fn clear(&mut self) {
        self.inner.clear();
    }
}

/// Writes typed messages into the app's registered message queue.
#[derive(bevy_ecs::system::SystemParam)]
pub struct MessageWriter<'w, T: Send + Sync + 'static> {
    inner: bevy_ecs::message::MessageWriter<'w, Message<T>>,
}
impl<T: Send + Sync + 'static> MessageWriter<'_, T> {
    pub fn write(&mut self, value: T) {
        self.inner.write(Message::new(value));
    }
    pub fn write_batch(&mut self, values: impl IntoIterator<Item = T>) {
        self.inner.write_batch(values.into_iter().map(Message::new));
    }
}

impl<T> Deref for Message<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
