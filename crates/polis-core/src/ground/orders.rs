//! The orders of the ground war and the events they cause. Every change of
//! the ground war goes through [`World::apply`] and is logged.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use polis_config::{GameMs, Param, Settings};

use super::battle::{self, Side, Support, Tactic, Unit};
use super::field::{Field, Terrain};
use super::troops::{Armour, Design, Gear, TroopClass, Weapon};
use super::{Army, ArmyId, DesignId, Front, Regiment, Report, Stance};
use crate::universe::{Good, PER_MILLE, Place, Price};
use crate::world::{Event, EventKind, PlayerId, Refusal, World};

/// What a player orders in the ground war.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GroundOrder {
    /// Make a design of a regiment.
    Design {
        /// Who.
        player: PlayerId,
        /// Its name.
        name: String,
        /// The class.
        class: TroopClass,
        /// The weapon.
        weapon: Weapon,
        /// The armour.
        armour: Armour,
        /// The gear.
        gear: Gear,
    },
    /// Raise a regiment of a design on an own world, into a new army or an
    /// army that stands there.
    Raise {
        /// Who.
        player: PlayerId,
        /// Where; it pays.
        world: Place,
        /// What.
        design: DesignId,
        /// Into which army; `None` for a new one.
        army: Option<ArmyId>,
    },
    /// Land an army from its own world on a foreign world.
    Land {
        /// Who.
        player: PlayerId,
        /// Which army.
        army: ArmyId,
        /// Where.
        target: Place,
    },
    /// Move an army on the battlefield.
    March {
        /// Who.
        player: PlayerId,
        /// Which army.
        army: ArmyId,
        /// To which tile.
        tile: u32,
    },
    /// Set how an army moves this turn.
    SetStance {
        /// Who.
        player: PlayerId,
        /// Which army.
        army: ArmyId,
        /// How.
        stance: Stance,
    },
    /// Set the tactic an army answers an attack with.
    SetTactic {
        /// Who.
        player: PlayerId,
        /// Which army.
        army: ArmyId,
        /// Which tactic.
        tactic: Tactic,
    },
    /// Attack an enemy army in reach.
    Attack {
        /// Who.
        player: PlayerId,
        /// The attacking army.
        army: ArmyId,
        /// The enemy army.
        target: ArmyId,
        /// The tactic of the attack.
        tactic: Tactic,
        /// What the command points pay for.
        support: Option<Support>,
    },
}

/// What happened in the ground war.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GroundEvent {
    /// A design was made.
    Designed {
        /// Whose.
        player: PlayerId,
        /// Its number.
        design: DesignId,
        /// Its name.
        name: String,
    },
    /// A regiment was raised.
    RegimentRaised {
        /// Whose.
        player: PlayerId,
        /// Where it was paid.
        world: Place,
        /// Into which army.
        army: ArmyId,
        /// Of which design.
        design: DesignId,
        /// What it cost.
        price: Price,
    },
    /// The battlefield of a world opened.
    FrontOpened {
        /// The world.
        world: Place,
        /// The militia that stands up for a world without a lord.
        militia: Option<ArmyId>,
    },
    /// An army landed.
    Landed {
        /// Whose.
        player: PlayerId,
        /// Which.
        army: ArmyId,
        /// On which world.
        world: Place,
        /// On which tile.
        tile: u32,
        /// The Promethium of the transport.
        promethium: i64,
    },
    /// An army moved.
    Marched {
        /// Whose.
        player: PlayerId,
        /// Which.
        army: ArmyId,
        /// From.
        from: u32,
        /// To.
        onto: u32,
        /// The steps it cost.
        steps: i64,
    },
    /// The stance of an army changed.
    StanceSet {
        /// Whose.
        player: PlayerId,
        /// Which.
        army: ArmyId,
        /// The new stance.
        stance: Stance,
    },
    /// The tactic of an army changed.
    TacticSet {
        /// Whose.
        player: PlayerId,
        /// Which.
        army: ArmyId,
        /// The new tactic.
        tactic: Tactic,
    },
    /// A battle was fought.
    BattleFought {
        /// The world.
        world: Place,
        /// The attacking army.
        attacker: ArmyId,
        /// The defending army.
        defender: ArmyId,
        /// The tactic of the attacker.
        tactic: Tactic,
        /// The tactic of the defender.
        answer: Tactic,
        /// What the attacker's command points paid for.
        support: Option<Support>,
        /// Whether the attacker won.
        attacker_won: bool,
        /// The rounds.
        rounds: i64,
        /// The soldiers the attacking side lost.
        attacker_lost: i64,
        /// The soldiers the defending side lost.
        defender_lost: i64,
    },
    /// A beaten army withdrew.
    Retreated {
        /// Which.
        army: ArmyId,
        /// To which tile.
        tile: u32,
    },
    /// An army was wiped out.
    Destroyed {
        /// Which.
        army: ArmyId,
    },
    /// A world changed hands by the fall of its fortress.
    WorldTaken {
        /// The new lord.
        player: PlayerId,
        /// The world.
        world: Place,
        /// The old lord.
        from: Option<PlayerId>,
    },
    /// No attacker is left on the battlefield; the armies return onto garrison.
    FrontClosed {
        /// The world.
        world: Place,
    },
}

/// The name of the regiments of a world without a lord.
const MILITIA: &str = "Miliz";

impl World {
    /// Carries out a ground order at `moment`.
    pub(crate) fn ground_order(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        order: &GroundOrder,
    ) -> Result<Vec<Event>, Refusal> {
        let mut kinds = Vec::new();
        match order {
            GroundOrder::Design {
                player,
                name,
                class,
                weapon,
                armour,
                gear,
            } => {
                let design = Design {
                    owner: Some(*player),
                    name: name.trim().to_owned(),
                    class: *class,
                    weapon: *weapon,
                    armour: *armour,
                    gear: *gear,
                };
                kinds.push(self.design(settings, moment, design)?);
            }
            GroundOrder::Raise {
                player,
                world,
                design,
                army,
            } => kinds.push(self.raise_regiment(settings, moment, *player, *world, *design, *army)?),
            GroundOrder::Land { player, army, target } => {
                kinds = self.land(settings, moment, *player, *army, *target)?;
            }
            GroundOrder::March { player, army, tile } => kinds = self.march(settings, moment, *player, *army, *tile)?,
            GroundOrder::SetStance { player, army, stance } => {
                let steps = stance.steps(settings, moment);
                let troops = self.own_army(*player, *army)?;
                if troops.acted {
                    return Err(Refusal::StanceLocked);
                }
                troops.stance = *stance;
                troops.steps = steps;
                kinds.push(GroundEvent::StanceSet {
                    player: *player,
                    army: *army,
                    stance: *stance,
                });
            }
            GroundOrder::SetTactic { player, army, tactic } => {
                self.own_army(*player, *army)?.tactic = *tactic;
                kinds.push(GroundEvent::TacticSet {
                    player: *player,
                    army: *army,
                    tactic: *tactic,
                });
            }
            GroundOrder::Attack {
                player,
                army,
                target,
                tactic,
                support,
            } => kinds = self.attack(settings, moment, *player, (*army, *target), *tactic, *support)?,
        }
        Ok(kinds
            .into_iter()
            .map(|kind| self.event(settings, moment, EventKind::Ground(kind)))
            .collect())
    }

    fn own_army(&mut self, player: PlayerId, army: ArmyId) -> Result<&mut Army, Refusal> {
        let troops = self.ground.armies.get_mut(&army).ok_or(Refusal::UnknownArmy)?;
        if troops.owner != Some(player) {
            return Err(Refusal::NotYourArmy);
        }
        Ok(troops)
    }

    fn lord(&self, world: Place) -> Option<PlayerId> {
        self.universe.planets.get(&world).and_then(|planet| planet.owner)
    }

    fn design(&mut self, settings: &Settings, moment: GameMs, design: Design) -> Result<GroundEvent, Refusal> {
        let player = design.owner.ok_or(Refusal::UnknownPlayer)?;
        if !self.players.contains_key(&player) {
            return Err(Refusal::UnknownPlayer);
        }
        let longest = settings.value(Param::GroundNameMaxChars, moment);
        if design.name.is_empty() || i64::try_from(design.name.chars().count()).unwrap_or(i64::MAX) > longest {
            return Err(Refusal::BadName);
        }
        let id = self.ground.next_design();
        let name = design.name.clone();
        self.ground.designs.insert(id, design);
        Ok(GroundEvent::Designed {
            player,
            design: id,
            name,
        })
    }

    fn raise_regiment(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        world: Place,
        design: DesignId,
        army: Option<ArmyId>,
    ) -> Result<GroundEvent, Refusal> {
        if !self.players.contains_key(&player) {
            return Err(Refusal::UnknownPlayer);
        }
        let planet = self.universe.planets.get(&world).ok_or(Refusal::UnknownWorld)?;
        if planet.owner != Some(player) {
            return Err(Refusal::NotYours);
        }
        let plan = self.ground.designs.get(&design).ok_or(Refusal::UnknownDesign)?;
        if plan.owner != Some(player) {
            return Err(Refusal::UnknownDesign);
        }
        let stats = plan.stats(settings, moment);
        if let Some(id) = army {
            let limit = settings.value(Param::GroundArmyRegimentsMax, moment);
            let troops = self.ground.armies.get(&id).ok_or(Refusal::UnknownArmy)?;
            if troops.owner != Some(player) {
                return Err(Refusal::NotYourArmy);
            }
            if troops.world != world {
                return Err(Refusal::ElsewhereArmy);
            }
            if i64::try_from(troops.regiments.len()).unwrap_or(i64::MAX) >= limit {
                return Err(Refusal::ArmyFull);
            }
        }
        if !planet.affords(stats.price) {
            return Err(Refusal::CannotPay(stats.price));
        }
        let tile = match (army, self.ground.fronts.get(&world)) {
            (None, Some(front)) => Some(
                free_near(
                    &front.field,
                    &self.ground.occupied(world),
                    front.field.fortress(),
                    false,
                )
                .ok_or(Refusal::NoRoom)?,
            ),
            _ => None,
        };
        let regiment = Regiment {
            design,
            soldiers: stats.soldiers,
        };
        let id = if let Some(id) = army {
            if let Some(troops) = self.ground.armies.get_mut(&id) {
                troops.regiments.push(regiment);
            }
            id
        } else {
            let number = self
                .ground
                .armies
                .values()
                .filter(|troops| troops.owner == Some(player))
                .count()
                + 1;
            let id = self.ground.next_army();
            self.ground.armies.insert(
                id,
                Army {
                    owner: Some(player),
                    name: format!("{number}. Armee"),
                    world,
                    tile,
                    stance: Stance::March,
                    steps: Stance::March.steps(settings, moment),
                    acted: false,
                    tactic: Tactic::Hold,
                    regiments: vec![regiment],
                },
            );
            id
        };
        if let Some(planet) = self.universe.planets.get_mut(&world) {
            planet.pay_price(stats.price);
        }
        Ok(GroundEvent::RegimentRaised {
            player,
            world,
            army: id,
            design,
            price: stats.price,
        })
    }

    fn land(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        army: ArmyId,
        target: Place,
    ) -> Result<Vec<GroundEvent>, Refusal> {
        let troops = self.ground.armies.get(&army).ok_or(Refusal::UnknownArmy)?;
        if troops.owner != Some(player) {
            return Err(Refusal::NotYourArmy);
        }
        if troops.tile.is_some() {
            return Err(Refusal::InField);
        }
        let origin = troops.world;
        let goal = self.universe.planets.get(&target).ok_or(Refusal::UnknownWorld)?;
        if goal.owner == Some(player) {
            return Err(Refusal::OwnWorld);
        }
        if !self.universe.knows(player, target.system_ref()) {
            return Err(Refusal::UnknownTarget);
        }
        if self.players.values().any(|seat| seat.capital == Some(target)) {
            return Err(Refusal::Capital);
        }
        let fuel = settings
            .value(Param::GroundLandingPromethium, moment)
            .saturating_mul(i64::try_from(troops.regiments.len()).unwrap_or(i64::MAX));
        let stock = self
            .universe
            .planets
            .get(&origin)
            .map_or(0, |planet| planet.stock_of(Good::Promethium));
        if stock < fuel {
            return Err(Refusal::NoFuel { needed: fuel, stock });
        }
        let mut kinds = Vec::new();
        if !self.ground.fronts.contains_key(&target) {
            kinds.push(self.open_front(settings, moment, target));
        }
        let front = &self.ground.fronts[&target];
        let landing = free_near(
            &front.field,
            &self.ground.occupied(target),
            front.field.fortress(),
            true,
        )
        .ok_or(Refusal::NoRoom)?;
        if let Some(planet) = self.universe.planets.get_mut(&origin) {
            *planet.stock.entry(Good::Promethium).or_insert(0) -= fuel;
        }
        if let Some(troops) = self.ground.armies.get_mut(&army) {
            troops.world = target;
            troops.tile = Some(landing);
            troops.acted = true;
            troops.steps = 0;
        }
        kinds.push(GroundEvent::Landed {
            player,
            army,
            world: target,
            tile: landing,
            promethium: fuel,
        });
        Ok(kinds)
    }

    /// Opens the battlefield of `world`: the lord's garrison takes the
    /// fortress and the hexes around it; a world without a lord and without
    /// a garrison raises its militia.
    fn open_front(&mut self, settings: &Settings, moment: GameMs, world: Place) -> GroundEvent {
        let field = Field::draw(settings, moment, world);
        let lord = self.lord(world);
        let mut militia = None;
        let garrison: Vec<ArmyId> = self
            .ground
            .armies
            .iter()
            .filter(|(_, troops)| troops.world == world && troops.tile.is_none())
            .map(|(id, _)| *id)
            .collect();
        if garrison.is_empty() && lord.is_none() {
            militia = self.raise_militia(settings, moment, world);
        }
        let mut taken = BTreeSet::new();
        for id in garrison.into_iter().chain(militia) {
            if let Some(tile) = free_near(&field, &taken, field.fortress(), false) {
                taken.insert(tile);
                if let Some(troops) = self.ground.armies.get_mut(&id) {
                    troops.tile = Some(tile);
                }
            }
        }
        self.ground.fronts.insert(
            world,
            Front {
                field,
                turn: 1,
                turn_start: moment,
                spent: BTreeMap::new(),
            },
        );
        GroundEvent::FrontOpened { world, militia }
    }

    fn raise_militia(&mut self, settings: &Settings, moment: GameMs, world: Place) -> Option<ArmyId> {
        let count = usize::try_from(settings.value(Param::GroundMilitiaRegiments, moment)).unwrap_or(0);
        if count == 0 {
            return None;
        }
        let existing = self
            .ground
            .designs
            .iter()
            .find(|(_, design)| design.owner.is_none())
            .map(|(id, _)| *id);
        let design = existing.unwrap_or_else(|| {
            let id = self.ground.next_design();
            self.ground.designs.insert(
                id,
                Design {
                    owner: None,
                    name: MILITIA.to_owned(),
                    class: TroopClass::Infantry,
                    weapon: Weapon::Standard,
                    armour: Armour::Light,
                    gear: Gear::Banner,
                },
            );
            id
        });
        let soldiers = self
            .ground
            .stats(settings, moment, design)
            .map_or(0, |stats| stats.soldiers);
        let name = self
            .universe
            .planets
            .get(&world)
            .map_or_else(|| MILITIA.to_owned(), |planet| format!("{MILITIA} von {}", planet.name));
        let id = self.ground.next_army();
        self.ground.armies.insert(
            id,
            Army {
                owner: None,
                name,
                world,
                tile: None,
                stance: Stance::Entrenched,
                steps: 0,
                acted: false,
                tactic: Tactic::Hold,
                regiments: vec![Regiment { design, soldiers }; count],
            },
        );
        Some(id)
    }

    /// The worlds `player` could land on, the nearest onto its capital first:
    /// known, not its own and not the capital of a realm.
    #[must_use]
    pub fn landing_targets(&self, player: PlayerId) -> Vec<Place> {
        let capitals: Vec<Place> = self.players.values().filter_map(|seat| seat.capital).collect();
        let Some(home) = self
            .players
            .get(&player)
            .and_then(|seat| seat.capital)
            .and_then(|capital| self.universe.systems.get(&capital.system_ref()))
        else {
            return Vec::new();
        };
        let mut found: Vec<(i64, Place)> = self
            .universe
            .planets
            .iter()
            .filter(|(place, planet)| {
                planet.owner != Some(player)
                    && !capitals.contains(place)
                    && self.universe.knows(player, place.system_ref())
            })
            .filter_map(|(place, _)| {
                let star = self.universe.systems.get(&place.system_ref())?;
                let (east, south) = (star.east - home.east, star.south - home.south);
                Some((
                    east.saturating_mul(east).saturating_add(south.saturating_mul(south)),
                    *place,
                ))
            })
            .collect();
        found.sort_unstable();
        found.into_iter().map(|(_, place)| place).collect()
    }

    /// The hexes an own army on a battlefield reaches this turn, with their steps.
    #[must_use]
    pub fn ground_reach(&self, settings: &Settings, moment: GameMs, army: ArmyId) -> BTreeMap<u32, i64> {
        let Some(troops) = self.ground.armies.get(&army) else {
            return BTreeMap::new();
        };
        let (Some(tile), Some(front)) = (troops.tile, self.ground.fronts.get(&troops.world)) else {
            return BTreeMap::new();
        };
        front.field.reach(
            settings,
            moment,
            tile,
            troops.steps,
            &self.ground.occupied(troops.world),
        )
    }

    /// Where `army` would stand onto attack `target`: its tile when they touch,
    /// else the cheapest tile in reach next onto the target with a step left.
    #[must_use]
    pub fn ground_approach(
        &self,
        settings: &Settings,
        moment: GameMs,
        army: ArmyId,
        target: ArmyId,
    ) -> Option<(u32, i64)> {
        let troops = self.ground.armies.get(&army)?;
        let enemy = self.ground.armies.get(&target)?;
        let (tile, goal) = (troops.tile?, enemy.tile?);
        if troops.world != enemy.world || troops.owner == enemy.owner || troops.steps < 1 {
            return None;
        }
        let front = self.ground.fronts.get(&troops.world)?;
        if front.field.neighbours(goal).contains(&tile) {
            return Some((tile, 0));
        }
        self.ground_reach(settings, moment, army)
            .into_iter()
            .filter(|(spot, cost)| troops.steps - cost >= 1 && front.field.neighbours(goal).contains(spot))
            .min_by_key(|(spot, cost)| (*cost, *spot))
    }

    /// The enemy armies `army` can attack this turn.
    #[must_use]
    pub fn ground_targets(&self, settings: &Settings, moment: GameMs, army: ArmyId) -> Vec<ArmyId> {
        let Some(troops) = self.ground.armies.get(&army) else {
            return Vec::new();
        };
        self.ground
            .on_field(troops.world)
            .filter(|(id, _, _)| self.ground_approach(settings, moment, army, *id).is_some())
            .map(|(id, _, _)| id)
            .collect()
    }

    fn march(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        army: ArmyId,
        tile: u32,
    ) -> Result<Vec<GroundEvent>, Refusal> {
        let troops = self.own_army(player, army)?;
        let (from, world) = (troops.tile.ok_or(Refusal::NotInField)?, troops.world);
        let cost = *self
            .ground_reach(settings, moment, army)
            .get(&tile)
            .ok_or(Refusal::OutOfReach)?;
        if let Some(troops) = self.ground.armies.get_mut(&army) {
            troops.tile = Some(tile);
            troops.steps -= cost;
            troops.acted = true;
        }
        let mut kinds = vec![GroundEvent::Marched {
            player,
            army,
            from,
            onto: tile,
            steps: cost,
        }];
        let fortress = self.ground.fronts.get(&world).map(|front| front.field.fortress());
        let lord = self.lord(world);
        if fortress == Some(tile) && lord != Some(player) {
            self.universe.grant(world, Some(player));
            kinds.push(GroundEvent::WorldTaken {
                player,
                world,
                from: lord,
            });
            kinds.extend(self.close_if_won(world));
        }
        Ok(kinds)
    }

    /// Closes the battlefield of `world` when no army but the lord's stands on it.
    fn close_if_won(&mut self, world: Place) -> Option<GroundEvent> {
        let lord = self.lord(world);
        if self.ground.on_field(world).any(|(_, troops, _)| troops.owner != lord) {
            return None;
        }
        self.ground.fronts.remove(&world)?;
        for troops in self.ground.armies.values_mut().filter(|troops| troops.world == world) {
            troops.tile = None;
        }
        Some(GroundEvent::FrontClosed { world })
    }

    fn side(&self, settings: &Settings, moment: GameMs, members: &[ArmyId], tactic: Tactic) -> Side {
        let mut units = Vec::new();
        for (position, id) in members.iter().enumerate() {
            let Some(troops) = self.ground.armies.get(id) else {
                continue;
            };
            for regiment in &troops.regiments {
                if let Some(stats) = self.ground.stats(settings, moment, regiment.design) {
                    units.push(Unit {
                        stats,
                        soldiers: regiment.soldiers,
                        late: position > 0,
                    });
                }
            }
        }
        let first = members.first().and_then(|id| self.ground.armies.get(id));
        Side {
            units,
            tactic,
            forced: first.is_some_and(|troops| troops.stance == Stance::Forced),
            entrenched: first.is_some_and(|troops| troops.stance == Stance::Entrenched),
            support: None,
        }
    }

    /// The army and the armies of the same owner next onto `tile` that join it.
    fn with_neighbours(&self, world: Place, field: &Field, army: ArmyId, tile: u32, other: ArmyId) -> Vec<ArmyId> {
        let owner = self.ground.armies.get(&army).map(|troops| troops.owner);
        let near = field.neighbours(tile);
        let mut members = vec![army];
        members.extend(
            self.ground
                .on_field(world)
                .filter(|(id, troops, there)| {
                    *id != army && *id != other && Some(troops.owner) == owner && near.contains(there)
                })
                .map(|(id, _, _)| id),
        );
        members
    }

    fn attack(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        (army, target): (ArmyId, ArmyId),
        tactic: Tactic,
        support: Option<Support>,
    ) -> Result<Vec<GroundEvent>, Refusal> {
        let troops = self.own_army(player, army)?;
        troops.tile.ok_or(Refusal::NotInField)?;
        let world = troops.world;
        let enemy = self.ground.armies.get(&target).ok_or(Refusal::UnknownArmy)?;
        if enemy.owner == Some(player) {
            return Err(Refusal::OwnTroops);
        }
        let (answer, defender_owner) = (enemy.tactic, enemy.owner);
        let (spot, cost) = self
            .ground_approach(settings, moment, army, target)
            .ok_or(Refusal::OutOfReach)?;
        let front = self.ground.fronts.get(&world).ok_or(Refusal::NotInField)?;
        let needed = support.map_or(0, |choice| choice.points(settings, moment));
        let left = front.points_left(settings, moment, player);
        if needed > left {
            return Err(Refusal::NoPoints { needed, left });
        }
        let field = front.field.clone();
        let mut kinds = Vec::new();
        let from = self
            .ground
            .armies
            .get(&army)
            .and_then(|troops| troops.tile)
            .unwrap_or(spot);
        if spot != from {
            kinds.push(GroundEvent::Marched {
                player,
                army,
                from,
                onto: spot,
                steps: cost,
            });
        }
        if let Some(troops) = self.ground.armies.get_mut(&army) {
            troops.tile = Some(spot);
            troops.steps = 0;
            troops.acted = true;
        }
        if let Some(front) = self.ground.fronts.get_mut(&world) {
            *front.spent.entry(player).or_insert(0) += needed;
        }
        let goal = self
            .ground
            .armies
            .get(&target)
            .and_then(|enemy| enemy.tile)
            .unwrap_or(spot);
        let attackers = self.with_neighbours(world, &field, army, spot, target);
        let defenders = self.with_neighbours(world, &field, target, goal, army);
        let mut attacking = self.side(settings, moment, &attackers, tactic);
        attacking.support = support;
        attacking.entrenched = false;
        let defending = self.side(settings, moment, &defenders, answer);
        let outcome = battle::fight(settings, moment, field.terrain(goal), &attacking, &defending);
        let attacker_lost = self.apply_losses(&attackers, &outcome.attacker_men);
        let defender_lost = self.apply_losses(&defenders, &outcome.defender_men);
        kinds.push(GroundEvent::BattleFought {
            world,
            attacker: army,
            defender: target,
            tactic,
            answer,
            support,
            attacker_won: outcome.attacker_won,
            rounds: outcome.rounds,
            attacker_lost,
            defender_lost,
        });
        let (loser, winner_hex, before) = if outcome.attacker_won {
            (target, spot, front_line(&defending))
        } else {
            (army, goal, front_line(&attacking))
        };
        kinds.push(self.beaten(settings, moment, &field, loser, winner_hex, before));
        for id in attackers.iter().chain(&defenders).skip(1) {
            if self
                .ground
                .armies
                .get(id)
                .is_some_and(|troops| troops.regiments.is_empty())
            {
                self.ground.armies.remove(id);
                kinds.push(GroundEvent::Destroyed { army: *id });
            }
        }
        let text = self.report_text(&kinds, army, target);
        let reports = self.ground.reports.entry(world).or_default();
        reports.push(Report {
            happened: moment,
            attacker: (army, Some(player)),
            defender: (target, defender_owner),
            text,
        });
        let keep = usize::try_from(settings.value(Param::GroundReportsKept, moment)).unwrap_or(usize::MAX);
        let surplus = reports.len().saturating_sub(keep);
        reports.drain(..surplus);
        kinds.extend(self.close_if_won(world));
        Ok(kinds)
    }

    /// Sets the soldiers after a battle; returns the soldiers lost. Empty regiments go.
    fn apply_losses(&mut self, members: &[ArmyId], soldiers: &[i64]) -> i64 {
        let mut after = soldiers.iter();
        let mut lost = 0;
        for id in members {
            let Some(troops) = self.ground.armies.get_mut(id) else {
                continue;
            };
            for regiment in &mut troops.regiments {
                let kept = after.next().copied().unwrap_or(regiment.soldiers);
                lost += regiment.soldiers - kept;
                regiment.soldiers = kept;
            }
            troops.regiments.retain(|regiment| regiment.soldiers > 0);
        }
        lost
    }

    /// The beaten army withdraws onto the nearest free tile at a distance from
    /// the winner, or is wiped out when too little is left or no tile is free.
    fn beaten(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        field: &Field,
        loser: ArmyId,
        winner: u32,
        before: i64,
    ) -> GroundEvent {
        let Some(troops) = self.ground.armies.get(&loser) else {
            return GroundEvent::Destroyed { army: loser };
        };
        let rest = troops.soldiers().saturating_mul(PER_MILLE);
        let broken = rest < before.saturating_mul(settings.value(Param::GroundBreakPermille, moment));
        let distance = u32::try_from(settings.value(Param::GroundRetreatDistance, moment)).unwrap_or(u32::MAX);
        let start = troops.tile.unwrap_or(winner);
        let occupied = self.ground.occupied(troops.world);
        let refuge = (!broken)
            .then(|| {
                nearest(field, start, |tile| {
                    !occupied.contains(&tile) && field.distance(tile, winner) >= distance
                })
            })
            .flatten();
        if let Some(tile) = refuge {
            if let Some(troops) = self.ground.armies.get_mut(&loser) {
                troops.tile = Some(tile);
            }
            GroundEvent::Retreated { army: loser, tile }
        } else {
            self.ground.armies.remove(&loser);
            GroundEvent::Destroyed { army: loser }
        }
    }

    fn report_text(&self, kinds: &[GroundEvent], army: ArmyId, target: ArmyId) -> String {
        let name = |id: ArmyId, fallback: &str| {
            self.ground
                .armies
                .get(&id)
                .map_or_else(|| fallback.to_owned(), |troops| troops.name.clone())
        };
        let mut parts = Vec::new();
        for kind in kinds {
            match kind {
                GroundEvent::BattleFought {
                    tactic,
                    answer,
                    attacker_won,
                    rounds,
                    attacker_lost,
                    defender_lost,
                    ..
                } => parts.push(format!(
                    "{} greift {} an ({} gegen {}). {} nach {rounds} Runden. Verluste: {attacker_lost} gegen {defender_lost} Mann.",
                    name(army, "Die Angreifer"),
                    name(target, "die Verteidiger"),
                    tactic.label(),
                    answer.label(),
                    if *attacker_won { "Sieg des Angreifers" } else { "Der Angriff ist abgeschlagen" },
                )),
                GroundEvent::Retreated { army: who, .. } => {
                    parts.push(format!("{} zieht sich zurück.", name(*who, "Die Geschlagenen")));
                }
                GroundEvent::Destroyed { .. } => parts.push("Eine Armee ist aufgerieben.".to_owned()),
                _ => {}
            }
        }
        parts.join(" ")
    }
}

/// The nearest tile from `start` (itself included) that passes `fits`.
fn nearest(field: &Field, start: u32, fits: impl Fn(u32) -> bool) -> Option<u32> {
    let mut seen = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(here) = queue.pop_front() {
        if field.terrain(here) != Terrain::Crater && fits(here) {
            return Some(here);
        }
        for next in field.neighbours(here) {
            if seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    None
}

/// A free tile near `centre`: on the landing zone when `landing`, else off it.
fn free_near(field: &Field, occupied: &BTreeSet<u32>, centre: u32, landing: bool) -> Option<u32> {
    if landing {
        return field
            .hexes()
            .filter(|tile| field.terrain(*tile) == Terrain::Landing && !occupied.contains(tile))
            .min_by_key(|tile| (field.distance(*tile, centre), *tile));
    }
    nearest(field, centre, |tile| {
        field.terrain(tile) != Terrain::Landing && !occupied.contains(&tile)
    })
}

impl super::Ground {
    fn next_army(&mut self) -> ArmyId {
        self.armies_made += 1;
        ArmyId(self.armies_made)
    }

    fn next_design(&mut self) -> DesignId {
        self.designs_made += 1;
        DesignId(self.designs_made)
    }
}

/// The soldiers of a side that stood in the line from the start.
fn front_line(side: &Side) -> i64 {
    side.units
        .iter()
        .filter(|unit| !unit.late)
        .map(|unit| unit.soldiers)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Command;

    const LEA: PlayerId = PlayerId(1);
    const TOM: PlayerId = PlayerId(2);
    const START: GameMs = GameMs(5);

    struct Case {
        world: World,
        settings: Settings,
        capital: Place,
        target: Place,
    }

    impl Case {
        fn new() -> Self {
            let settings = Settings::defaults();
            let mut world = World::default();
            for name in ["Lea", "Tom"] {
                world
                    .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                    .unwrap();
            }
            let capital = world.players[&LEA].capital.unwrap();
            let stock = &mut world.universe.planets.get_mut(&capital).unwrap().stock;
            stock.insert(Good::Adamant, 1_000_000);
            stock.insert(Good::Psikristall, 1_000_000);
            let target = *world
                .universe
                .planets
                .iter()
                .find(|(place, planet)| planet.owner.is_none() && world.universe.knows(LEA, place.system_ref()))
                .unwrap()
                .0;
            Self {
                world,
                settings,
                capital,
                target,
            }
        }

        fn order(&mut self, order: GroundOrder) -> Result<Vec<GroundEvent>, Refusal> {
            self.order_at(START, order)
        }

        fn order_at(&mut self, moment: GameMs, order: GroundOrder) -> Result<Vec<GroundEvent>, Refusal> {
            let events = self.world.apply(&self.settings, moment, &Command::Ground(order))?;
            Ok(events
                .into_iter()
                .map(|event| match event.kind {
                    EventKind::Ground(kind) => kind,
                    other => panic!("{other:?}"),
                })
                .collect())
        }

        fn design(&mut self, player: PlayerId, class: TroopClass) -> DesignId {
            match self.order(GroundOrder::Design {
                player,
                name: format!("{class:?}"),
                class,
                weapon: Weapon::Standard,
                armour: Armour::Standard,
                gear: Gear::Banner,
            }) {
                Ok(events) => match events[0] {
                    GroundEvent::Designed { design, .. } => design,
                    _ => panic!("no design"),
                },
                Err(refusal) => panic!("{refusal}"),
            }
        }

        fn raise(&mut self, design: DesignId, army: Option<ArmyId>) -> Result<ArmyId, Refusal> {
            let world = self.capital;
            self.order(GroundOrder::Raise {
                player: LEA,
                world,
                design,
                army,
            })
            .map(|events| match events[0] {
                GroundEvent::RegimentRaised { army, .. } => army,
                _ => panic!("no regiment"),
            })
        }

        /// An army of Lea with `count` regiments of `class` in garrison on the capital.
        fn army(&mut self, class: TroopClass, count: usize) -> ArmyId {
            let design = self.design(LEA, class);
            let army = self.raise(design, None).unwrap();
            for _ in 1..count {
                self.raise(design, Some(army)).unwrap();
            }
            army
        }

        fn land(&mut self, army: ArmyId) -> Result<Vec<GroundEvent>, Refusal> {
            let target = self.target;
            self.order(GroundOrder::Land {
                player: LEA,
                army,
                target,
            })
        }

        fn put(&mut self, army: ArmyId, tile: u32) {
            let troops = self.world.ground.armies.get_mut(&army).unwrap();
            troops.tile = Some(tile);
            troops.steps = 3;
            troops.acted = false;
        }

        fn front(&self) -> &Front {
            &self.world.ground.fronts[&self.target]
        }

        fn stock(&self, good: Good) -> i64 {
            self.world.universe.planets[&self.capital].stock_of(good)
        }
    }

    #[test]
    fn a_design_needs_a_name_and_a_player() {
        let mut case = Case::new();
        let order = |player, name: &str| GroundOrder::Design {
            player,
            name: name.to_owned(),
            class: TroopClass::Walker,
            weapon: Weapon::Heavy,
            armour: Armour::Heavy,
            gear: Gear::Smoke,
        };
        assert_eq!(
            case.order(order(LEA, "  Eisenwand ")),
            Ok(vec![GroundEvent::Designed {
                player: LEA,
                design: DesignId(1),
                name: "Eisenwand".to_owned()
            }])
        );
        assert_eq!(case.world.ground.designs[&DesignId(1)].class, TroopClass::Walker);
        assert_eq!(case.order(order(LEA, "  ")), Err(Refusal::BadName));
        assert_eq!(case.order(order(PlayerId(9), "X")), Err(Refusal::UnknownPlayer));
        let long = "x".repeat(41);
        assert_eq!(case.order(order(LEA, &long)), Err(Refusal::BadName));
        assert!(case.order(order(LEA, &"ä".repeat(40))).is_ok(), "letters, not bytes");
        assert_eq!(case.world.ground.designs_made, 2);
        assert_eq!(case.world.seq, 6, "four join events and two designs");
    }

    #[test]
    fn a_regiment_is_raised_and_paid_on_an_own_world() {
        let mut case = Case::new();
        let design = case.design(LEA, TroopClass::Infantry);
        let adamant = case.stock(Good::Adamant);
        let events = case
            .order(GroundOrder::Raise {
                player: LEA,
                world: case.capital,
                design,
                army: None,
            })
            .unwrap();
        let price = Price {
            adamant: 945,
            psikristall: 210,
        };
        assert_eq!(
            events,
            vec![GroundEvent::RegimentRaised {
                player: LEA,
                world: case.capital,
                army: ArmyId(1),
                design,
                price
            }]
        );
        assert_eq!(case.stock(Good::Adamant), adamant - 945);
        let army = &case.world.ground.armies[&ArmyId(1)];
        assert_eq!(army.name, "1. Armee");
        assert_eq!((army.owner, army.world, army.tile), (Some(LEA), case.capital, None));
        assert_eq!(
            (army.stance, army.steps, army.acted, army.tactic),
            (Stance::March, 3, false, Tactic::Hold)
        );
        assert_eq!(army.regiments, vec![Regiment { design, soldiers: 120 }]);
        assert_eq!(case.raise(design, Some(ArmyId(1))), Ok(ArmyId(1)));
        assert_eq!(case.world.ground.armies[&ArmyId(1)].regiments.len(), 2);
        assert_eq!(case.raise(design, None), Ok(ArmyId(2)));
        assert_eq!(case.world.ground.armies[&ArmyId(2)].name, "2. Armee");
    }

    #[test]
    fn raising_is_refused_for_good_reasons() {
        let mut case = Case::new();
        let design = case.design(LEA, TroopClass::Infantry);
        let foreign = case.design(TOM, TroopClass::Infantry);
        let toms = case.world.players[&TOM].capital.unwrap();
        let raise = |player, world, design, army| GroundOrder::Raise {
            player,
            world,
            design,
            army,
        };
        assert_eq!(
            case.order(raise(PlayerId(9), case.capital, design, None)),
            Err(Refusal::UnknownPlayer)
        );
        assert_eq!(case.order(raise(LEA, toms, design, None)), Err(Refusal::NotYours));
        let nowhere = Place {
            galaxy: 99,
            system: 1,
            position: 1,
        };
        assert_eq!(
            case.order(raise(LEA, nowhere, design, None)),
            Err(Refusal::UnknownWorld)
        );
        assert_eq!(
            case.order(raise(LEA, case.capital, foreign, None)),
            Err(Refusal::UnknownDesign)
        );
        assert_eq!(
            case.order(raise(LEA, case.capital, DesignId(9), None)),
            Err(Refusal::UnknownDesign)
        );
        assert_eq!(case.raise(design, Some(ArmyId(4))), Err(Refusal::UnknownArmy));
        case.order(raise(TOM, toms, foreign, None)).unwrap();
        assert_eq!(case.raise(design, Some(ArmyId(1))), Err(Refusal::NotYourArmy));
        let army = case.raise(design, None).unwrap();
        case.world.ground.armies.get_mut(&army).unwrap().world = toms;
        assert_eq!(case.raise(design, Some(army)), Err(Refusal::ElsewhereArmy));
        case.world.ground.armies.get_mut(&army).unwrap().world = case.capital;
        case.settings
            .change(Param::GroundArmyRegimentsMax, 2, START, true)
            .unwrap();
        assert_eq!(case.raise(design, Some(army)), Ok(army));
        assert_eq!(case.raise(design, Some(army)), Err(Refusal::ArmyFull));
        case.settings
            .change(Param::GroundInfantryPsikristall, 9_000_000, START, true)
            .unwrap();
        assert!(matches!(case.raise(design, None), Err(Refusal::CannotPay(_))));
        case.settings
            .change(Param::GroundInfantryPsikristall, 200, START, true)
            .unwrap();
        let price = case.world.ground.price(&case.settings, START, design).unwrap();
        let stock = &mut case.world.universe.planets.get_mut(&case.capital).unwrap().stock;
        stock.insert(Good::Adamant, price.adamant - 1);
        stock.insert(Good::Psikristall, price.psikristall);
        assert!(matches!(case.raise(design, None), Err(Refusal::CannotPay(_))));
        let stock = &mut case.world.universe.planets.get_mut(&case.capital).unwrap().stock;
        stock.insert(Good::Adamant, price.adamant);
        assert!(case.raise(design, None).is_ok(), "exactly the stock is enough");
        assert_eq!(case.stock(Good::Adamant), 0);
        assert_eq!(case.stock(Good::Psikristall), 0);
    }

    #[test]
    fn a_landing_opens_the_field_and_the_militia_stands_up() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Infantry, 3);
        let promethium = case.stock(Good::Promethium);
        let events = case.land(army).unwrap();
        assert_eq!(
            events,
            vec![
                GroundEvent::FrontOpened {
                    world: case.target,
                    militia: Some(ArmyId(2))
                },
                GroundEvent::Landed {
                    player: LEA,
                    army,
                    world: case.target,
                    tile: 27,
                    promethium: 1500
                }
            ]
        );
        assert_eq!(case.stock(Good::Promethium), promethium - 1500);
        let front = case.front();
        assert_eq!((front.turn, front.turn_start), (1, START));
        assert_eq!(front.field.fortress(), 34);
        let militia = &case.world.ground.armies[&ArmyId(2)];
        assert_eq!(militia.owner, None);
        assert_eq!(militia.tile, Some(34));
        assert_eq!(militia.regiments.len(), 4);
        assert_eq!(militia.regiments[0].soldiers, 120);
        assert_eq!((militia.stance, militia.tactic), (Stance::Entrenched, Tactic::Hold));
        assert!(militia.name.starts_with("Miliz von "));
        let lea = &case.world.ground.armies[&army];
        assert_eq!(
            (lea.world, lea.tile, lea.steps, lea.acted),
            (case.target, Some(27), 0, true)
        );
        assert_eq!(case.land(army), Err(Refusal::InField));
        let second = case.army(TroopClass::Infantry, 1);
        let again = case.land(second).unwrap();
        assert!(
            matches!(again[..], [GroundEvent::Landed { tile, .. }] if tile != 27 && case.front().field.terrain(tile) == Terrain::Landing)
        );
        assert_eq!(
            case.world
                .ground
                .designs
                .values()
                .filter(|design| design.owner.is_none())
                .count(),
            1
        );
    }

    #[test]
    fn a_landing_is_refused_for_good_reasons() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Infantry, 2);
        let land = |player, army, target| GroundOrder::Land { player, army, target };
        assert_eq!(case.order(land(LEA, ArmyId(9), case.target)), Err(Refusal::UnknownArmy));
        assert_eq!(case.order(land(TOM, army, case.target)), Err(Refusal::NotYourArmy));
        assert_eq!(case.order(land(LEA, army, case.capital)), Err(Refusal::OwnWorld));
        let nowhere = Place {
            galaxy: 99,
            system: 1,
            position: 1,
        };
        assert_eq!(case.order(land(LEA, army, nowhere)), Err(Refusal::UnknownWorld));
        let unknown = *case
            .world
            .universe
            .planets
            .keys()
            .find(|place| !case.world.universe.knows(LEA, place.system_ref()))
            .unwrap();
        assert_eq!(case.order(land(LEA, army, unknown)), Err(Refusal::UnknownTarget));
        let toms = case.world.players[&TOM].capital.unwrap();
        case.world.universe.reveal(LEA, toms.system_ref());
        assert_eq!(case.order(land(LEA, army, toms)), Err(Refusal::Capital));
        let planet = case.world.universe.planets.get_mut(&case.capital).unwrap();
        planet.stock.insert(Good::Promethium, 999);
        assert_eq!(
            case.land(army),
            Err(Refusal::NoFuel {
                needed: 1000,
                stock: 999
            })
        );
        case.world
            .universe
            .planets
            .get_mut(&case.capital)
            .unwrap()
            .stock
            .insert(Good::Promethium, 1000);
        assert!(case.land(army).is_ok(), "exactly the fuel is enough");
        assert_eq!(case.stock(Good::Promethium), 0);
    }

    #[test]
    fn a_full_landing_zone_takes_no_one() {
        let mut case = Case::new();
        let first = case.army(TroopClass::Infantry, 1);
        case.land(first).unwrap();
        let zone: Vec<u32> = case
            .front()
            .field
            .hexes()
            .filter(|tile| case.front().field.terrain(*tile) == Terrain::Landing)
            .collect();
        for tile in zone.iter().filter(|tile| **tile != 27) {
            let id = ArmyId(100 + tile);
            let mut troops = case.world.ground.armies[&first].clone();
            troops.tile = Some(*tile);
            case.world.ground.armies.insert(id, troops);
        }
        let late = case.army(TroopClass::Infantry, 1);
        assert_eq!(case.land(late), Err(Refusal::NoRoom));
        assert_eq!(case.world.ground.armies[&late].tile, None, "nothing changed");
    }

    #[test]
    fn the_lord_defends_with_the_garrison_instead_of_a_militia() {
        let mut case = Case::new();
        case.world.universe.grant(case.target, Some(TOM));
        let toms_design = case.design(TOM, TroopClass::Marksmen);
        case.world.universe.planets.get_mut(&case.target).unwrap().stock =
            case.world.universe.planets[&case.capital].stock.clone();
        let target = case.target;
        case.order(GroundOrder::Raise {
            player: TOM,
            world: target,
            design: toms_design,
            army: None,
        })
        .unwrap();
        case.order(GroundOrder::Raise {
            player: TOM,
            world: target,
            design: toms_design,
            army: None,
        })
        .unwrap();
        let army = case.army(TroopClass::Infantry, 1);
        let events = case.land(army).unwrap();
        assert_eq!(
            events[0],
            GroundEvent::FrontOpened {
                world: target,
                militia: None
            }
        );
        assert_eq!(
            case.world.ground.armies[&ArmyId(1)].tile,
            Some(34),
            "the first garrison holds the fortress"
        );
        let second = case.world.ground.armies[&ArmyId(2)].tile.unwrap();
        assert_eq!(case.front().field.terrain(second), Terrain::Suburb);
        // Tom raises a third army kept: it goes onto the field next onto the fortress
        case.order(GroundOrder::Raise {
            player: TOM,
            world: target,
            design: toms_design,
            army: None,
        })
        .unwrap();
        let third = case
            .world
            .ground
            .armies
            .values()
            .filter(|troops| troops.owner == Some(TOM))
            .nth(2)
            .unwrap();
        assert!(
            third
                .tile
                .is_some_and(|tile| case.front().field.distance(tile, 34) == 1)
        );
    }

    #[test]
    fn no_militia_when_the_numbers_say_none() {
        let mut case = Case::new();
        case.settings
            .change(Param::GroundMilitiaRegiments, 0, START, true)
            .unwrap();
        let army = case.army(TroopClass::Infantry, 1);
        let events = case.land(army).unwrap();
        assert_eq!(
            events[0],
            GroundEvent::FrontOpened {
                world: case.target,
                militia: None
            }
        );
        assert_eq!(case.world.ground.on_field(case.target).count(), 1);
    }

    #[test]
    fn armies_march_by_their_steps_and_stances() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Infantry, 1);
        let march = |tile| GroundOrder::March {
            player: LEA,
            army,
            tile,
        };
        assert_eq!(case.order(march(1)), Err(Refusal::NotInField));
        case.land(army).unwrap();
        assert_eq!(
            case.order(march(28)),
            Err(Refusal::OutOfReach),
            "no steps after the landing"
        );
        case.put(army, 27);
        let reach = case.world.ground_reach(&case.settings, START, army);
        let (goal, cost) = reach
            .iter()
            .max_by_key(|(_, cost)| **cost)
            .map(|(tile, cost)| (*tile, *cost))
            .unwrap();
        assert_eq!(cost, 3);
        assert_eq!(
            case.order(march(goal)),
            Ok(vec![GroundEvent::Marched {
                player: LEA,
                army,
                from: 27,
                onto: goal,
                steps: 3
            }])
        );
        let troops = &case.world.ground.armies[&army];
        assert_eq!((troops.tile, troops.steps, troops.acted), (Some(goal), 0, true));
        let stance = |stance| GroundOrder::SetStance {
            player: LEA,
            army,
            stance,
        };
        assert_eq!(case.order(stance(Stance::Forced)), Err(Refusal::StanceLocked));
        case.world
            .apply(
                &case.settings,
                GameMs(3_600_005),
                &Command::Ground(stance(Stance::Forced)),
            )
            .unwrap();
        assert_eq!(case.world.ground.armies[&army].steps, 5, "a new turn, a new stance");
        assert_eq!(case.world.ground.armies[&army].stance, Stance::Forced);
        assert_eq!(
            case.order_at(GameMs(3_600_005), stance(Stance::Entrenched))
                .unwrap()
                .len(),
            1
        );
        assert_eq!(case.world.ground.armies[&army].steps, 0);
        assert!(case.world.ground_reach(&case.settings, START, army).is_empty());
        assert_eq!(
            case.order_at(
                GameMs(3_600_005),
                GroundOrder::SetTactic {
                    player: LEA,
                    army,
                    tactic: Tactic::Range
                }
            ),
            Ok(vec![GroundEvent::TacticSet {
                player: LEA,
                army,
                tactic: Tactic::Range
            }])
        );
        assert_eq!(case.world.ground.armies[&army].tactic, Tactic::Range);
        assert_eq!(
            case.order(GroundOrder::SetTactic {
                player: TOM,
                army,
                tactic: Tactic::Hold
            }),
            Err(Refusal::NotYourArmy)
        );
        assert_eq!(
            case.world.ground_reach(&case.settings, START, ArmyId(99)),
            BTreeMap::new()
        );
        assert!(
            case.world.ground_reach(&case.settings, START, ArmyId(2)).is_empty(),
            "the militia sits"
        );
    }

    #[test]
    fn the_strong_take_the_fortress_and_the_world() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Walker, 8);
        case.land(army).unwrap();
        let militia = ArmyId(2);
        case.put(army, 33);
        assert_eq!(case.world.ground_targets(&case.settings, START, army), vec![militia]);
        let events = case
            .order(GroundOrder::Attack {
                player: LEA,
                army,
                target: militia,
                tactic: Tactic::Assault,
                support: Some(Support::Orbital),
            })
            .unwrap();
        let GroundEvent::BattleFought {
            attacker_won,
            defender_lost,
            answer,
            ..
        } = events[0]
        else {
            panic!("{events:?}")
        };
        assert!(attacker_won);
        assert_eq!(answer, Tactic::Hold);
        assert!(defender_lost > 0);
        assert!(
            matches!(events[1], GroundEvent::Destroyed { army } | GroundEvent::Retreated { army, .. } if army == militia)
        );
        assert_eq!(case.front().spent[&LEA], 2);
        assert_eq!(case.world.ground.reports[&case.target].len(), 1);
        assert!(
            case.world.ground.reports[&case.target][0]
                .text
                .contains("Sieg des Angreifers"),
            "{}",
            case.world.ground.reports[&case.target][0].text
        );
        assert_eq!(case.world.ground.reports[&case.target][0].attacker, (army, Some(LEA)));
        assert_eq!(case.world.ground.reports[&case.target][0].defender, (militia, None));
        // the fortress may still hold the militia if it retreated; clear it
        if let Some(troops) = case.world.ground.armies.get_mut(&militia) {
            troops.tile = Some(8);
        }
        case.put(army, 33);
        let events = case
            .order(GroundOrder::March {
                player: LEA,
                army,
                tile: 34,
            })
            .unwrap();
        assert_eq!(
            events[1],
            GroundEvent::WorldTaken {
                player: LEA,
                world: case.target,
                from: None
            }
        );
        assert_eq!(case.world.universe.planets[&case.target].owner, Some(LEA));
        if case.world.ground.armies.contains_key(&militia) {
            assert_eq!(events.len(), 2, "the militia still stands: the field stays open");
        } else {
            assert_eq!(events[2], GroundEvent::FrontClosed { world: case.target });
            assert!(!case.world.ground.fronts.contains_key(&case.target));
            assert_eq!(case.world.ground.armies[&army].tile, None);
        }
    }

    #[test]
    fn the_weak_are_beaten_off_and_wiped_out() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Battery, 1);
        case.land(army).unwrap();
        case.put(army, 33);
        let events = case
            .order(GroundOrder::Attack {
                player: LEA,
                army,
                target: ArmyId(2),
                tactic: Tactic::Assault,
                support: None,
            })
            .unwrap();
        assert!(matches!(
            events[0],
            GroundEvent::BattleFought {
                attacker_won: false,
                ..
            }
        ));
        assert_eq!(events[1], GroundEvent::Destroyed { army });
        assert_eq!(events[2], GroundEvent::FrontClosed { world: case.target });
        assert!(!case.world.ground.armies.contains_key(&army));
        assert!(!case.world.ground.fronts.contains_key(&case.target));
        assert_eq!(
            case.world.ground.armies[&ArmyId(2)].tile,
            None,
            "the militia returns to garrison"
        );
    }

    #[test]
    fn an_attack_is_refused_for_good_reasons() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Infantry, 2);
        let attack = |player, army, target, support| GroundOrder::Attack {
            player,
            army,
            target,
            tactic: Tactic::Flank,
            support,
        };
        assert_eq!(case.order(attack(LEA, army, ArmyId(2), None)), Err(Refusal::NotInField));
        case.land(army).unwrap();
        let other = case.army(TroopClass::Infantry, 1);
        case.land(other).unwrap();
        assert_eq!(case.order(attack(LEA, army, other, None)), Err(Refusal::OwnTroops));
        assert_eq!(
            case.order(attack(LEA, army, ArmyId(99), None)),
            Err(Refusal::UnknownArmy)
        );
        assert_eq!(
            case.order(attack(TOM, army, ArmyId(2), None)),
            Err(Refusal::NotYourArmy)
        );
        assert_eq!(case.order(attack(LEA, army, ArmyId(2), None)), Err(Refusal::OutOfReach));
        case.put(army, 33);
        case.world
            .ground
            .fronts
            .get_mut(&case.target)
            .unwrap()
            .spent
            .insert(LEA, 1);
        assert_eq!(
            case.order(attack(LEA, army, ArmyId(2), Some(Support::Orbital))),
            Err(Refusal::NoPoints { needed: 2, left: 1 })
        );
        assert!(
            case.order(attack(LEA, army, ArmyId(2), Some(Support::Smoke))).is_ok(),
            "one point is enough for smoke"
        );
    }

    #[test]
    fn an_army_marches_up_before_it_attacks() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Walker, 8);
        case.land(army).unwrap();
        case.put(army, 31);
        let (spot, cost) = case
            .world
            .ground_approach(&case.settings, START, army, ArmyId(2))
            .unwrap();
        assert!(case.front().field.neighbours(34).contains(&spot));
        assert!((1..=2).contains(&cost));
        let events = case
            .order(GroundOrder::Attack {
                player: LEA,
                army,
                target: ArmyId(2),
                tactic: Tactic::Assault,
                support: None,
            })
            .unwrap();
        assert_eq!(
            events[0],
            GroundEvent::Marched {
                player: LEA,
                army,
                from: 31,
                onto: spot,
                steps: cost
            }
        );
        let troops = &case.world.ground.armies[&army];
        assert_eq!((troops.tile, troops.steps, troops.acted), (Some(spot), 0, true));
        assert_eq!(
            case.world.ground_approach(&case.settings, START, army, ArmyId(2)),
            None,
            "no steps left"
        );
    }

    #[test]
    fn neighbours_join_the_battle() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Infantry, 2);
        case.land(army).unwrap();
        let helper = case.army(TroopClass::Infantry, 2);
        case.land(helper).unwrap();
        case.put(army, 33);
        case.put(helper, 32);
        let alone = {
            let mut lonely = case.world.clone();
            lonely.ground.armies.get_mut(&helper).unwrap().tile = Some(0);
            lonely
                .apply(
                    &case.settings,
                    START,
                    &Command::Ground(GroundOrder::Attack {
                        player: LEA,
                        army,
                        target: ArmyId(2),
                        tactic: Tactic::Range,
                        support: None,
                    }),
                )
                .unwrap()
        };
        let together = case
            .order(GroundOrder::Attack {
                player: LEA,
                army,
                target: ArmyId(2),
                tactic: Tactic::Range,
                support: None,
            })
            .unwrap();
        let lost = |kind: &EventKind| match kind {
            EventKind::Ground(GroundEvent::BattleFought { defender_lost, .. }) => *defender_lost,
            _ => 0,
        };
        let GroundEvent::BattleFought { defender_lost, .. } = together[0] else {
            panic!()
        };
        assert!(defender_lost > lost(&alone[0].kind), "the neighbour fights too");
        assert!(case.world.ground.armies[&helper].soldiers() < 240, "and takes losses");
    }

    #[test]
    fn the_field_keeps_only_the_last_reports() {
        let mut case = Case::new();
        case.settings.change(Param::GroundReportsKept, 1, START, true).unwrap();
        case.settings
            .change(Param::GroundBreakPermille, 0, START, true)
            .unwrap();
        case.settings
            .change(Param::GroundRetreatDistance, 1, START, true)
            .unwrap();
        let army = case.army(TroopClass::Walker, 8);
        case.land(army).unwrap();
        for moment in [START, GameMs(3_600_005)] {
            case.put(army, 33);
            if let Some(troops) = case.world.ground.armies.get_mut(&ArmyId(2)) {
                troops.tile = Some(34);
            }
            case.order_at(
                moment,
                GroundOrder::Attack {
                    player: LEA,
                    army,
                    target: ArmyId(2),
                    tactic: Tactic::Assault,
                    support: None,
                },
            )
            .unwrap();
        }
        assert_eq!(case.world.ground.reports[&case.target].len(), 1);
        assert_eq!(case.world.ground.reports[&case.target][0].happened, GameMs(3_600_005));
    }

    #[test]
    fn a_new_army_on_a_full_field_finds_no_room() {
        let mut case = Case::new();
        case.world.universe.grant(case.target, Some(TOM));
        let toms = case.design(TOM, TroopClass::Infantry);
        case.world.universe.planets.get_mut(&case.target).unwrap().stock =
            case.world.universe.planets[&case.capital].stock.clone();
        let army = case.army(TroopClass::Infantry, 1);
        case.land(army).unwrap();
        let hexes: Vec<u32> = case.front().field.hexes().collect();
        for tile in hexes {
            if case.world.ground.army_at(case.target, tile).is_none() {
                let mut troops = case.world.ground.armies[&army].clone();
                troops.tile = Some(tile);
                case.world.ground.armies.insert(ArmyId(1000 + tile), troops);
            }
        }
        let target = case.target;
        assert_eq!(
            case.order(GroundOrder::Raise {
                player: TOM,
                world: target,
                design: toms,
                army: None
            }),
            Err(Refusal::NoRoom)
        );
    }

    #[test]
    fn the_nearest_foreign_worlds_come_first() {
        let case = Case::new();
        let targets = case.world.landing_targets(LEA);
        assert_ne!(targets.len(), 0);
        assert_eq!(
            targets[0].system_ref(),
            case.capital.system_ref(),
            "first the worlds of the own system"
        );
        assert!(!targets.contains(&case.capital));
        let toms = case.world.players[&TOM].capital.unwrap();
        assert!(!targets.contains(&toms));
        assert!(
            targets
                .iter()
                .all(|place| case.world.universe.knows(LEA, place.system_ref()))
        );
        let home = case.world.universe.systems[&case.capital.system_ref()];
        let far = |place: &Place| {
            let star = case.world.universe.systems[&place.system_ref()];
            (star.east - home.east).pow(2) + (star.south - home.south).pow(2)
        };
        assert!(targets.windows(2).all(|pair| far(&pair[0]) <= far(&pair[1])));
        assert_eq!(case.world.landing_targets(PlayerId(7)).len(), 0);
        let mut owned = Case::new();
        let first = owned.world.landing_targets(LEA)[0];
        owned.world.universe.grant(first, Some(LEA));
        assert!(!owned.world.landing_targets(LEA).contains(&first));
    }

    #[test]
    fn the_refusals_of_the_ground_war_speak_german() {
        assert_eq!(
            Refusal::NoPoints { needed: 2, left: 1 }.to_string(),
            "Zu wenig Befehlspunkte: 2 nötig, 1 da"
        );
        assert_eq!(
            Refusal::NoFuel { needed: 3, stock: 1 }.to_string(),
            "Zu wenig Promethium für die Landung: 3 nötig, 1 da"
        );
    }

    impl Case {
        /// The field of the target without terrain: plain hexes and the landing zone.
        fn flatten(&mut self) {
            let field = &mut self.world.ground.fronts.get_mut(&self.target).unwrap().field;
            let width = field.width;
            for (tile, terrain) in (0..).zip(field.terrain.iter_mut()) {
                *terrain = if tile % width == 0 {
                    Terrain::Landing
                } else {
                    Terrain::Plain
                };
            }
        }

        fn steps(&mut self, army: ArmyId, steps: i64) {
            self.world.ground.armies.get_mut(&army).unwrap().steps = steps;
        }
    }

    #[test]
    fn an_approach_needs_a_step_to_spare_for_the_blow() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Infantry, 1);
        case.land(army).unwrap();
        case.flatten();
        let militia = ArmyId(2);
        case.put(militia, 40);
        let (settings, world) = (&case.settings, &case.world);
        assert!(
            world.ground_approach(settings, START, army, militia).is_none(),
            "no steps after the landing"
        );
        case.put(army, 39);
        case.steps(army, 1);
        assert_eq!(
            case.world.ground_approach(&case.settings, START, army, militia),
            Some((39, 0))
        );
        case.steps(army, 0);
        assert_eq!(case.world.ground_approach(&case.settings, START, army, militia), None);
        case.put(army, 37);
        case.steps(army, 2);
        assert_eq!(
            case.world.ground_approach(&case.settings, START, army, militia),
            None,
            "no step left to strike"
        );
        case.steps(army, 3);
        let (spot, cost) = case
            .world
            .ground_approach(&case.settings, START, army, militia)
            .unwrap();
        assert_eq!(cost, 2);
        assert!(case.front().field.neighbours(40).contains(&spot));
    }

    #[test]
    fn a_side_counts_the_neighbours_late_and_takes_the_stance_of_the_first() {
        let mut case = Case::new();
        let first = case.army(TroopClass::Infantry, 2);
        let second = case.army(TroopClass::Marksmen, 1);
        let members = [first, second];
        let side = case.world.side(&case.settings, START, &members, Tactic::Hold);
        let late: Vec<bool> = side.units.iter().map(|unit| unit.late).collect();
        assert_eq!(late, [false, false, true]);
        assert_eq!(
            (side.forced, side.entrenched, side.tactic),
            (false, false, Tactic::Hold)
        );
        case.world.ground.armies.get_mut(&first).unwrap().stance = Stance::Forced;
        let forced = case.world.side(&case.settings, START, &members, Tactic::Hold);
        assert_eq!((forced.forced, forced.entrenched), (true, false));
        case.world.ground.armies.get_mut(&first).unwrap().stance = Stance::Entrenched;
        let entrenched = case.world.side(&case.settings, START, &members, Tactic::Hold);
        assert_eq!((entrenched.forced, entrenched.entrenched), (false, true));
        case.world.ground.armies.get_mut(&second).unwrap().stance = Stance::Forced;
        case.world.ground.armies.get_mut(&first).unwrap().stance = Stance::March;
        let march = case.world.side(&case.settings, START, &members, Tactic::Hold);
        assert_eq!(
            (march.forced, march.entrenched),
            (false, false),
            "only the first army counts"
        );
    }

    #[test]
    fn a_regiment_without_soldiers_is_gone() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Infantry, 2);
        let lost = case.world.apply_losses(&[army], &[0, 50]);
        assert_eq!(lost, 120 + 70);
        let regiments: Vec<i64> = case.world.ground.armies[&army]
            .regiments
            .iter()
            .map(|regiment| regiment.soldiers)
            .collect();
        assert_eq!(regiments, [50]);
    }

    #[test]
    fn the_beaten_withdraw_unless_broken() {
        let mut case = Case::new();
        let army = case.army(TroopClass::Infantry, 1);
        case.land(army).unwrap();
        case.flatten();
        case.world.ground.armies.remove(&ArmyId(2));
        case.put(army, 31);
        let field = case.front().field.clone();
        let event = case.world.beaten(&case.settings, START, &field, army, 32, 480);
        let GroundEvent::Retreated { army: who, tile } = event else {
            panic!("{event:?}")
        };
        assert_eq!(who, army);
        assert!(field.distance(tile, 32) >= 2, "{tile}");
        assert_ne!(tile, 31);
        assert_eq!(case.world.ground.armies[&army].tile, Some(tile));
        case.put(army, 31);
        let broken = case.world.beaten(&case.settings, START, &field, army, 32, 481);
        assert_eq!(broken, GroundEvent::Destroyed { army });
    }

    #[test]
    fn the_report_tells_who_withdrew_and_who_was_wiped_out() {
        let case = Case::new();
        let text = case.world.report_text(
            &[
                GroundEvent::Retreated {
                    army: ArmyId(1),
                    tile: 3,
                },
                GroundEvent::Destroyed { army: ArmyId(2) },
            ],
            ArmyId(1),
            ArmyId(2),
        );
        assert_eq!(text, "Die Geschlagenen zieht sich zurück. Eine Armee ist aufgerieben.");
    }

    #[test]
    fn the_front_line_counts_only_who_stood_from_the_start() {
        let stats = Design {
            owner: None,
            name: String::new(),
            class: TroopClass::Infantry,
            weapon: Weapon::Standard,
            armour: Armour::Standard,
            gear: Gear::Banner,
        }
        .stats(&Settings::defaults(), START);
        let unit = |soldiers, late| Unit { stats, soldiers, late };
        let side = Side {
            units: vec![unit(100, false), unit(20, false), unit(500, true)],
            tactic: Tactic::Hold,
            forced: false,
            entrenched: false,
            support: None,
        };
        assert_eq!(front_line(&side), 120);
    }

    #[test]
    fn a_lord_without_a_garrison_calls_no_militia() {
        let mut case = Case::new();
        let target = case.target;
        case.world.universe.grant(target, Some(TOM));
        let army = case.army(TroopClass::Infantry, 1);
        let events = case.land(army).unwrap();
        assert!(events.contains(&GroundEvent::FrontOpened {
            world: target,
            militia: None
        }));
        assert_eq!(case.world.ground.on_field(target).count(), 1, "only the landed army");
    }
}
