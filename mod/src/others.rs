//! The other players of this dimension on the world map, however far away: the server's mod
//! `hub_map_players` tells their places while the map is open. The minimap never shows them.
//! On a server without that mod the map shows only the players near, from the radar.
use std::sync::{Arc, Mutex};

use mod_api::{
    ClientHost, DrawContext, HandlerThread, IPayloadContext, IPayloadHandler, PayloadBytes, PayloadHandleError,
    PayloadId, Registrar,
};

use crate::radar::Class;
use crate::{State, gfx};

/// To the server: the map is open, where is everyone? The body is empty.
const ASK: &str = "hub_atlas:ask";
/// From the server: the answer (see [`parse`]).
const PLAYERS: &str = "hub_atlas:players";
/// Both sides must declare the same one: a change of [`parse`]'s format needs other channels,
/// or older clients could not join.
const VERSION: &str = "1";
/// Ticks between two asks while the map is open.
const EVERY: u32 = 20;
/// Seconds a move is drawn over: about the time to the next answer.
const GLIDE: f64 = 1.0;
/// Seconds without an answer after which the places are too old to show.
const OLD: f64 = 5.0;
/// At most this many players are read from an answer.
const MOST: usize = 500;

/// The last answer not yet read by a tick.
static ANSWER: Mutex<Option<String>> = Mutex::new(None);

#[derive(Clone, Debug, PartialEq)]
pub struct Other {
    pub name: String,
    from: [f64; 2],
    to: [f64; 2],
}

#[derive(Default)]
pub struct Others {
    list: Vec<Other>,
    /// When the list came, on the frame clock.
    at: f64,
    /// Ticks until the next ask.
    wait: u32,
}

/// An answer: the dimension on the first line, then a player a line, `name<TAB>x<TAB>z` in
/// whole blocks.
fn parse(text: &str) -> Option<(&str, Vec<(String, [f64; 2])>)> {
    let mut lines = text.lines();
    let dim = lines.next().filter(|d| !d.is_empty())?;
    let players = lines
        .take(MOST)
        .filter_map(|line| {
            let mut part = line.split('\t');
            let name = part.next().filter(|n| !n.is_empty())?;
            let (x, z) = (part.next()?.parse::<i32>().ok()?, part.next()?.parse::<i32>().ok()?);
            Some((name.to_owned(), [f64::from(x) + 0.5, f64::from(z) + 0.5]))
        })
        .collect();
    Some((dim, players))
}

struct FromServer;

impl IPayloadHandler for FromServer {
    fn handle(&self, payload: PayloadBytes, _: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        if let (Ok(text), Ok(mut answer)) = (String::from_utf8(payload.0), ANSWER.lock()) {
            *answer = Some(text);
        }
        Ok(())
    }
}

/// Only the server's mod hears an ask; the declaration needs a handler.
struct Nothing;

impl IPayloadHandler for Nothing {
    fn handle(&self, _: PayloadBytes, _: &mut dyn IPayloadContext) -> Result<(), PayloadHandleError> {
        Ok(())
    }
}

/// Optional: a server without the mod is joined as before.
pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar(VERSION).optional().executes_on(HandlerThread::Main);
    view.play_to_server(PayloadId(ASK.to_owned()), Arc::new(Nothing));
    view.play_to_client(PayloadId(PLAYERS.to_owned()), Some(Arc::new(FromServer)));
}

impl Others {
    pub fn clear(&mut self) {
        *self = Self::default();
        if let Ok(mut answer) = ANSWER.lock() {
            *answer = None;
        }
    }

    /// Takes an answer that came at `clock`; one about another dimension is dropped.
    fn take(&mut self, text: &str, dim: &str, clock: f64) {
        let Some((_, players)) = parse(text).filter(|(d, _)| *d == dim) else { return };
        let list = players
            .into_iter()
            .map(|(name, to)| {
                let from = self.list.iter().find(|o| o.name == name).map_or(to, |o| o.place(clock - self.at));
                // A teleport is not a walk across the map.
                let far = (0..2).any(|i| (to[i] - from[i]).abs() > crate::TELEPORT * f64::from(EVERY));
                Other { name, from: if far { to } else { from }, to }
            })
            .collect();
        self.list = list;
        self.at = clock;
    }
}

impl Other {
    /// Where it is drawn `since` seconds after its answer came.
    fn place(&self, since: f64) -> [f64; 2] {
        let t = (since / GLIDE).clamp(0.0, 1.0);
        [0, 1].map(|i| self.from[i] + (self.to[i] - self.from[i]) * t)
    }
}

impl State {
    /// Once a tick: reads the answer and, while the world map is open, asks again.
    pub(crate) fn tick_others(&mut self, host: &mut dyn ClientHost, open: bool) {
        let answer = ANSWER.lock().ok().and_then(|mut a| a.take());
        if !open {
            // Places from the last time the map was open are not shown at the next.
            self.others = Others::default();
            return;
        }
        if let Some(text) = answer {
            self.others.take(&text, &self.dim, self.clock);
        }
        if self.clock - self.others.at > OLD {
            self.others.list.clear();
        }
        if self.others.wait > 0 {
            self.others.wait -= 1;
            return;
        }
        self.others.wait = EVERY - 1;
        let ask = PayloadId(ASK.to_owned());
        if host.has_channel(&ask) {
            let _ = host.send_payload_to_server(&ask, PayloadBytes(Vec::new()));
        }
    }

    /// Draws the players the server told of, but those the radar draws already, and every
    /// player's name under them. Returns the name of the one under `mouse`.
    pub(crate) fn draw_others(
        &self,
        draw: &mut dyn DrawContext,
        mouse: [f32; 2],
        place: impl Fn(f64, f64) -> Option<[f32; 2]>,
    ) -> Option<String> {
        let mut hovered = None;
        let near = || self.radar.blips.iter().filter(|b| b.class == Class::Player);
        let face = crate::faces::index("player").filter(|_| self.config.icons);
        let mut names: Vec<(&str, [f32; 2])> = Vec::new();
        for blip in near() {
            let [x, z] = blip.place(f64::from(self.partial));
            names.extend(place(x, z).map(|at| (blip.name.as_str(), at)));
        }
        for other in &self.others.list {
            if near().any(|b| b.name == other.name) {
                continue;
            }
            let [x, z] = other.place(self.clock - self.others.at);
            let Some(at) = place(x, z) else { continue };
            if face.and_then(|index| self.draw_face(draw, index, at, 10.0, 0xFFFF_FFFF)).is_none() {
                gfx::dot(draw, at, Class::Player.rgb(), 2.25);
            }
            if (mouse[0] - at[0]).abs() <= 6.0 && (mouse[1] - at[1]).abs() <= 6.0 {
                hovered = Some(other.name.clone());
            }
            names.push((&other.name, at));
        }
        for (name, at) in names {
            let tw = draw.text_width(name);
            let plate = [(at[0] - tw / 2.0 - 2.0).round(), (at[1] + 7.0).round(), tw + 4.0, 10.0];
            if !self.covers_rect(plate) {
                draw.fill(plate, 0xFF18_1A1C);
                draw.text(name, [plate[0] + 2.0, plate[1] + 1.0], 0xFFFF_FFFF, false);
            }
        }
        hovered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIM: &str = "minecraft:overworld";

    #[test]
    fn answers_are_read() {
        let (dim, list) = parse("minecraft:overworld\nAnna\t10\t-20\nbad\nBob\t1\tx\nOleh\t-3\t4").unwrap();
        assert_eq!(dim, DIM);
        assert_eq!(list, [("Anna".to_owned(), [10.5, -19.5]), ("Oleh".to_owned(), [-2.5, 4.5])]);
        assert_eq!(parse("minecraft:overworld").unwrap().1, []);
        assert!(parse("").is_none());
    }

    #[test]
    fn players_glide_between_answers_and_leave_with_them() {
        let mut o = Others::default();
        o.take("minecraft:overworld\nAnna\t0\t0\nBob\t5\t5", DIM, 10.0);
        o.take("minecraft:overworld\nAnna\t8\t0", DIM, 11.0);
        assert_eq!(o.list.len(), 1);
        assert_eq!(o.list[0].place(0.0), [0.5, 0.5]);
        assert_eq!(o.list[0].place(0.5), [4.5, 0.5]);
        assert_eq!(o.list[0].place(9.0), [8.5, 0.5]);
        // Another dimension's answer, come late, changes nothing.
        o.take("minecraft:the_nether\nBob\t1\t1", DIM, 12.0);
        assert_eq!(o.list[0].name, "Anna");
        // A teleport jumps.
        o.take("minecraft:overworld\nAnna\t5000\t0", DIM, 13.0);
        assert_eq!(o.list[0].place(0.0), [5000.5, 0.5]);
    }
}
