use std::ops::{Index, IndexMut};

use glam::Vec2;

use crate::{entity::Entity, renderer::renderer2d::Renderer2D};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EntityId {
    index: usize,    // position in the entities vector in world
    generation: u32, // generation number of the entity
}

pub struct Slot {
    generation: u32,        // generation number of the slot
    entity: Option<Entity>, // Actual Entity
}

pub struct World {
    entities: Vec<Slot>, // Entities Vector contains slots
    free_indices: Vec<usize>, // free indices in the vector(position becomes free after an entity despawns)
}

// Indexing Entities Vector based on EntityId
impl Index<EntityId> for World {
    type Output = Entity;

    fn index(&self, id: EntityId) -> &Self::Output {
        let slot = &self.entities[id.index];

        assert_eq!(
            slot.generation, id.generation,
            "Attempted to access a stale EntityId (expected generation {}, found {}",
            slot.generation, id.generation
        );

        slot.entity
            .as_ref()
            .expect("Slot has matching generation but contains no entity")
    }
}

// Indexing Entities Vector based on EntityId
impl IndexMut<EntityId> for World {
    fn index_mut(&mut self, id: EntityId) -> &mut Self::Output {
        let slot = &mut self.entities[id.index];

        assert_eq!(
            slot.generation, id.generation,
            "Attempted to access a stale EntityId (expected generation {}, found {}",
            slot.generation, id.generation
        );

        slot.entity
            .as_mut()
            .expect("Slot has matching generation but contains no entity")
    }
}

impl World {
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            free_indices: Vec::new(),
        }
    }

    pub fn spawn(&mut self, entity: Entity) -> EntityId {
        // If an index is free, give the entity the position in the free slot
        if let Some(index) = self.free_indices.pop() {
            let slot = &mut self.entities[index];
            slot.entity = Some(entity);
            return EntityId {
                index: index,
                generation: slot.generation,
            };
        }
        // Else create a new slot
        let slot = Slot {
            generation: 0,
            entity: Some(entity),
        };
        self.entities.push(slot);
        EntityId {
            index: self.entities.len() - 1,
            generation: 0,
        }
    }

    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        let slot = self.entities.get(id.index)?;
        if slot.generation != id.generation {
            return None;
        }
        slot.entity.as_ref()
    }

    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        let slot = self.entities.get_mut(id.index)?;
        if slot.generation != id.generation {
            return None;
        }
        slot.entity.as_mut()
    }

    pub fn despawn(&mut self, id: EntityId) {
        let Some(slot) = self.entities.get_mut(id.index) else {
            return;
        };
        if slot.generation != id.generation || slot.entity.is_none() {
            return;
        }
        slot.entity = None; // Set slot entity to None
        slot.generation += 1; // Increase generation counter
        self.free_indices.push(id.index); // Push the free index
    }

    pub fn step(&mut self, gravity: Vec2, dt: f32) -> Vec<(EntityId, EntityId)> {
        for slot in self.entities.iter_mut() {
            let Some(entity) = &mut slot.entity else {
                continue;
            };
            entity.fixed_update(gravity, dt);

            let Some(body) = &mut entity.body
            else {
                continue;
            };
            body.is_grounded = false;
        }

        let mut collisions = Vec::new();

        for i in 0..self.entities.len() {
            let (left, right) = self.entities.split_at_mut(i + 1);
            let slot_a = &mut left[i];
            let Some(entity_a) = slot_a.entity.as_mut() else {
                continue;
            };
            for (offset, slot_b) in right.iter_mut().enumerate() {
                let Some(entity_b) = slot_b.entity.as_mut() else {
                    continue;
                };
                if entity_a.collides(entity_b) {
                    collisions.push((
                        EntityId {
                            index: i,
                            generation: slot_a.generation,
                        },
                        EntityId {
                            index: i + 1 + offset,
                            generation: slot_b.generation,
                        },
                    ));
                }
            }
        }

        collisions
    }

    pub fn render(&self, renderer: &mut Renderer2D) {
        for slot in &self.entities {
            let Some(entity) = &slot.entity else {
                continue;
            };
            entity.render(&mut *renderer);
        }
    }

    pub fn find_by_tag(&self, tag: &str) -> Option<EntityId> {
        for (idx, slot) in self.entities.iter().enumerate() {
            let Some(ent) = &slot.entity else {
                continue;
            };
            if ent.has_tag(tag) {
                return Some(EntityId {
                    index: idx,
                    generation: slot.generation,
                });
            }
        }
        None
    }

    pub fn find_all_by_tag(&self, tag: &str) -> Vec<EntityId> {
        let mut result = Vec::new();
        for (idx, slot) in self.entities.iter().enumerate() {
            let Some(ent) = &slot.entity else {
                continue;
            };
            if ent.has_tag(tag) {
                result.push(EntityId {
                    index: idx,
                    generation: slot.generation,
                })
            }
        }
        result
    }

    pub fn match_tags(
        &self,
        pair: (EntityId, EntityId),
        tag_a: &str,
        tag_b: &str,
    ) -> Option<(EntityId, EntityId)> {

        let a = self.get(pair.0)?;
        let b = self.get(pair.1)?;

        if a.has_tag(tag_a) && b.has_tag(tag_b) {
            return Some((pair.0, pair.1));
        }
        if b.has_tag(tag_a) && a.has_tag(tag_b) {
            return Some((pair.1, pair.0));
        }
        None
    }

    pub fn update(&mut self, dt: f32) {
        for slot in self.entities.iter_mut() {
            if let Some(entity) = &mut slot.entity {
                entity.update(dt);
            }
        }
    }
}
