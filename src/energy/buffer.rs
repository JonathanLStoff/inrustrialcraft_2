use super::Injected;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buffer {
    pub energy: i32,
    pub capacity: i32,

    pub max_in: i32,

    pub over: i32,
}

impl Buffer {

    pub const fn new(energy: i32, capacity: i32, max_in: i32) -> Self {
        Self {
            energy,
            capacity,
            max_in,
            over: 0,
        }
    }

    pub const fn demand(&self) -> i32 {
        self.capacity.saturating_sub(self.energy)
    }

    pub fn inject(&mut self, packet: i32) -> Injected {
        if packet > self.max_in {
            return Injected::Explodes;
        }
        let room = (self.capacity + self.over - self.energy).max(0);
        let took = packet.min(room);
        self.energy += took;
        Injected::Took {
            left: packet - took,
        }
    }
}
