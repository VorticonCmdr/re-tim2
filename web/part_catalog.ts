// Canonical metadata, categories, capability tags, and icon caching for all 149 TIM2 part types (0..=148).

export type PartCategory =
  | "All"
  | "Balls & Movers"
  | "Ramps & Walls"
  | "Ropes & Belts"
  | "Motors & Power"
  | "Lasers & Optics"
  | "Fire, Air & Explosives"
  | "Animals & People"
  | "Gadgets & Traps"
  | "Pipes & Pinball"
  | "Scenery & Holiday";

export const PART_CATEGORIES: PartCategory[] = [
  "All",
  "Balls & Movers",
  "Ramps & Walls",
  "Ropes & Belts",
  "Motors & Power",
  "Lasers & Optics",
  "Fire, Air & Explosives",
  "Animals & People",
  "Gadgets & Traps",
  "Pipes & Pinball",
  "Scenery & Holiday",
];

export interface RawPartMeta {
  type: number;
  name: string;
  info: string;
  flags: number;
  flags2: number;
  flags3: number;
}

export interface PartCatalogEntry {
  type: number;
  name: string;
  category: PartCategory;
  summary: string;
  tags: string[];
  flags: number;
  flags2: number;
  flags3: number;
}

const DEFAULT_NAMES: Record<number, string> = {
  0: "Bowling Ball",
  1: "Brick Wall",
  2: "Incline",
  3: "Tipsy Trailer",
  4: "Balloon",
  5: "Conveyor Belt",
  6: "Mouse Motor",
  7: "Pulley",
  8: "Belt",
  9: "Basketball",
  10: "Rope",
  11: "Laundry Basket",
  12: "Curie Cat",
  13: "Jack-in-the-Box",
  14: "Gear",
  15: "Fish Tank",
  16: "Bike Pump",
  17: "Bucket",
  18: "Cannon",
  19: "Dynamite",
  20: "Phazer Pulse",
  21: "Electric Switch",
  22: "Remote Control",
  23: "Boat Cleat",
  24: "Electric Fan",
  25: "Flashlight",
  26: "Generator",
  27: "Super Phazer",
  29: "Lava Lamp",
  30: "Magnifying Glass",
  31: "Mandrill Motor",
  32: "Boris the Bat",
  33: "Cupid",
  34: "Santa Claus",
  35: "Boxing Glove",
  36: "Rocket",
  37: "Hedge Trimmers",
  38: "Solar Panel",
  39: "Springboard",
  40: "Pinwheel",
  41: "Explosion",
  42: "Newton Mouse",
  43: "Cannonball",
  44: "Tennis Ball",
  45: "Aladdin's Lamp",
  46: "Soccer Ball",
  47: "Curved Pipe",
  49: "Popped Rope",
  50: "Electric Motor",
  51: "Vacuum",
  52: "8-Ball",
  53: "Thumb Tack",
  54: "Mel Schlemming",
  55: "RC Explosives",
  57: "Large Curved Pipe",
  58: "Mel's House",
  59: "Super Ball",
  60: "Baseball",
  61: "Alligator",
  62: "Coffee Pot",
  64: "Pinball Bumper",
  65: "Leprechaun",
  66: "Mouse Hole",
  67: "Can Opener",
  68: "Tuna Can",
  69: "Anti-Gravity Pad",
  70: "Missile",
  71: "Wood Wall",
  72: "Peg / Pin",
  73: "Trap Door",
  74: "Nitroglycerine",
  75: "Match-on-a-Spring",
  76: "Steel Cable",
  77: "Tin Snips",
  78: "Flint & Tinder",
  79: "Hot Air Balloon",
  80: "Fireworks",
  81: "Toaster",
  86: "Large Gear",
  88: "Accelerator Tube",
  89: "Trans-Roto-Matic",
  90: "Roto-Trans Converter",
  91: "Red Laser",
  92: "Green Laser",
  93: "Blue Laser",
  94: "Angled Mirror",
  95: "Laser Mixer",
  96: "Laser Plug",
  97: "Large Straight Pipe",
  98: "Pipe T/Cross",
  99: "Log Incline",
  100: "Wood Incline",
  101: "Ice Incline",
  102: "Conveyor Incline",
  107: "Electric Mixer",
  108: "Leaky Bucket",
  109: "Blimp",
  116: "Pinball Flipper",
  117: "Pool Cue",
  119: "Pool Pocket",
  120: "Electrical Outlet",
  126: "Pipe Incline",
  127: "Timer",
  136: "Message Computer",
  137: "Egg Timer",
  138: "Candle",
  139: "Teeter-Totter",
  148: "Laser Detector",
};

const TIPS: Record<number, string> = {
  0: "Heavy rolling ball — barely bounces and easily tips teeter-totters or wakes motors.",
  1: "Solid resizable wall segment. Drag edges to extend horizontally or vertically.",
  2: "Angled ramp that guides rolling and falling parts. Resizable and flippable.",
  3: "Tipsy Trailer lever platform. Connect ropes to either end or tip with weight.",
  4: "Buoyant balloon that lifts ropes until popped by sharp points, lasers, or gears.",
  5: "Belt-driven conveyor moving objects along its top surface (reverse by flipping).",
  6: "Hamster cage motor — any bump wakes the mouse to drive connected belts.",
  7: "Guides ropes around corners and redirects pulling forces cleanly.",
  8: "Connects two rotating hubs (motors, gears, conveyors) to transmit torque.",
  9: "Medium bouncy ball suitable for ramps, hoops, and springboards.",
  10: "Connects two anchors (and pulleys) to transmit pull forces and hang loads.",
  11: "Open basket that catches falling balls and can hang from ropes.",
  12: "Curie Cat spots mice, fish tanks, or open cans up to 400px ahead and sprints.",
  13: "Belt-driven Jack-in-the-Box that pops up when spun.",
  14: "Meshes with adjacent gears or connects by belt to pass rotation.",
  15: "Shatters on heavy impact, spilling water and attracting Curie Cat.",
  16: "Press the top plunger to emit a directional puff of air.",
  17: "Rope-attachable bucket that fills with heavy objects to pull pulleys down.",
  18: "Rotate to 6 aim angles. Light the fuse with heat/sparks to fire a cannonball.",
  19: "Fuse-lit explosive that blasts nearby parts and carves brick walls.",
  21: "Plug appliances in and bump the switch lever to toggle electrical power.",
  22: "Placing the Remote Control lets you immediately place its paired RC Explosives. Drop a weight straight onto the plunger to detonate!",
  23: "Fixed anchor pin for tying off ropes and hanging baskets or balloons.",
  24: "Plugged-in fan that blows lightweight objects, balloons, and extinguishes flames.",
  25: "Bump the top button to shine a light beam (powers Solar Panels).",
  26: "Spin via belt to generate electricity for connected appliances.",
  27: "Pull the cord to fire a rapid Phazer pulse that pops balloons & triggers TNT.",
  29: "Pull the chain to turn on the glowing Lava Lamp.",
  30: "Focuses light beams into heat to ignite fuses, candles, or rockets.",
  31: "Motor powered by a mandrill pedaling when bumped or spooked by a cat.",
  32: "Flying bat creature that reacts to collisions and light.",
  33: "Animated Cupid character that walks and reacts to nearby impacts.",
  34: "Holiday appliance that animates when powered by an electrical outlet.",
  35: "Bump the rear button to launch a forceful horizontal punch.",
  36: "Rotate to 3 directions. Ignite its fuse to launch straight forward.",
  37: "Spring-loaded cutter that snips ropes passing through its blades.",
  38: "Generates power when illuminated by a Flashlight or bright light source.",
  39: "Launches objects falling onto its top pad strongly upward.",
  40: "Spins when blown by air streams or hit, driving attached belts.",
  42: "Scurries along floors, climbs ledges, and bolts when scared by Curie Cat.",
  45: "Open flame lamp — lights fuses and heats air; extinguished by wind.",
  47: "Curved pipe section that redirects balls and Mel smoothly around 90° turns.",
  50: "Electric motor that spins attached belts whenever plugged into live power.",
  51: "Sucks lightweight objects upward toward its nozzle when powered.",
  53: "Sharp tack (4 rotations) — pops balloons, hot air balloons, and blimps.",
  54: "Mel Schlemming walks forward, rides pipes, and heads for Mel's House.",
  55: "Explosive bundle paired with a Remote Control trigger.",
  57: "Large curved pipe elbow (4 orientations) for guiding big balls & Mel.",
  58: "Goal destination shelter for Mel Schlemming.",
  59: "High-bounce rubber ball that retains lots of energy on every hop.",
  61: "Alligator snaps at objects and creatures passing in front of its jaws.",
  62: "Plug in to boil water and emit rising steam that lifts light parts.",
  64: "Pinball bumper that kicks colliding objects radially away at high speed.",
  65: "Holiday Leprechaun character with playful reactions on contact.",
  66: "Portal/spawn shelter associated with Newton Mouse.",
  67: "Triggers and opens a nearby tuna can to attract Curie Cat.",
  69: "Powered pad creating an upward anti-gravity column directly above it.",
  70: "Armed projectile (3 angles) that flies on ignition and blasts on impact.",
  72: "Small fixed peg/pin for deflecting balls or anchoring ropes.",
  73: "Opens downward when a heavy object (>100 mass) lands on top.",
  74: "Highly unstable bottle that explodes on almost any collision.",
  75: "Pull the cord to pop a lit match upward to ignite nearby fuses.",
  76: "Heavy-duty steel cable connecting rope anchors cleanly.",
  77: "Bladed tool that cuts cables and ropes cleanly on trigger.",
  78: "Strike the edge to throw sparks that ignite nearby fuses or explosives.",
  79: "Large buoyant balloon; reacts to heat, wind, ropes, and sharp objects.",
  80: "Ignites and shoots celebratory rockets into the air.",
  81: "Drop an object into the slot to pop it high into the air after a short delay.",
  86: "Large gear for slower/wider meshing and belt ratios.",
  88: "Boosts balls and creatures straight through at high speed.",
  89: "Converts linear rope pulls into rotational belt torque.",
  90: "Converts rotational belt torque into linear rope pulls.",
  91: "Fires a Red laser beam (4 orientations). Bounces off Angled Mirrors.",
  92: "Fires a Green laser beam (4 orientations). Bounces off Angled Mirrors.",
  93: "Fires a Blue laser beam (4 orientations). Bounces off Angled Mirrors.",
  94: "Reflects laser beams cleanly at 90° angles (4 orientations).",
  95: "Combines incoming Red/Green/Blue laser beams into mixed colors.",
  96: "Electrical outlet activated when struck by the matching laser color.",
  97: "Large straight pipe guide (horizontal or vertical).",
  98: "T/Cross pipe junction for routing balls across multiple paths.",
  107: "Powered electric mixer that whips/throws nearby dynamic objects.",
  108: "Bucket that drips/loses weight while hanging from a rope.",
  109: "Steerable blimp propelled when powered; pops from tacks, gears, or phazers.",
  116: "Springy pinball flipper that launches balls along its sweeping arc.",
  117: "Aim across 7 angles; bump the rear butt end to shoot a ball forward.",
  119: "Pocket trap that swallows balls landing inside its opening.",
  120: "Always-on wall outlet providing power to up to two plugged-in parts.",
  136: "Displays a message popup when bumped from above.",
  137: "Drop something on top to start its timed countdown trigger.",
  138: "Steady open flame that ignites fuses and pops balloons; wind blows it out.",
  139: "Classic teeter-totter! Attach ropes to either end or tip with falling weight.",
  148: "Detects incoming laser beams to trigger logic/events.",
};

const CATEGORY_SETS: Array<[PartCategory, number[]]> = [
  ["Balls & Movers", [0, 9, 43, 44, 46, 52, 59, 60]],
  ["Ramps & Walls", [1, 2, 71, 99, 100, 101, 102, 126, 72]],
  ["Ropes & Belts", [3, 7, 8, 10, 11, 17, 23, 76, 89, 90, 108, 139]],
  ["Motors & Power", [5, 6, 13, 14, 21, 26, 31, 38, 40, 50, 86, 96, 107, 120, 127, 137]],
  ["Lasers & Optics", [25, 27, 29, 30, 91, 92, 93, 94, 95, 148]],
  ["Fire, Air & Explosives", [4, 16, 18, 19, 22, 24, 36, 45, 51, 55, 62, 69, 70, 74, 75, 78, 79, 80, 109, 138]],
  ["Animals & People", [12, 15, 32, 33, 42, 54, 58, 61, 65, 66, 67, 68]],
  ["Gadgets & Traps", [35, 37, 39, 53, 73, 77, 81, 136]],
  ["Pipes & Pinball", [47, 57, 64, 88, 97, 98, 116, 117, 119]],
  ["Scenery & Holiday", [34]],
];

const CATEGORY_MAP = new Map<number, PartCategory>();
for (const [cat, ids] of CATEGORY_SETS) {
  for (const id of ids) CATEGORY_MAP.set(id, cat);
}

// Transient / internal runtime part types hidden from Workshop Catalog.
const HIDDEN_WORKSHOP_TYPES = new Set<number>([20, 41, 43, 49, 55]);

const AIR_TYPES = new Set<number>([16, 24, 51, 62, 69]);
const HEAT_TYPES = new Set<number>([30, 45, 62, 75, 78, 138]);
const EXPLOSIVE_TYPES = new Set<number>([18, 19, 22, 36, 55, 70, 74, 80]);
const LASER_TYPES = new Set<number>([25, 27, 91, 92, 93, 94, 95, 96, 148]);
const ANIMAL_TYPES = new Set<number>([6, 12, 15, 31, 32, 33, 42, 54, 61, 65]);
const ROTATE_TYPES = new Set<number>([18, 36, 47, 53, 57, 70, 88, 91, 92, 93, 94, 95, 117, 119]);

const catalogMap = new Map<number, PartCatalogEntry>();
const iconCache = new Map<string, string>();

function deriveTags(pt: number, flags: number, flags2: number, flags3: number): string[] {
  const tags: string[] = [];
  if ((flags & 0x4000) === 0) tags.push("Dynamic");
  if ((flags2 & 0x0001) !== 0 || pt === 8) tags.push("Belt");
  if ((flags2 & 0x0004) !== 0 || pt === 10 || pt === 76) tags.push("Rope");
  if ((flags3 & 0x0001) !== 0) tags.push("Plug");
  if ((flags3 & 0x0002) !== 0) tags.push("Outlet");
  if (LASER_TYPES.has(pt)) tags.push("Laser");
  if (AIR_TYPES.has(pt)) tags.push("Air");
  if (HEAT_TYPES.has(pt)) tags.push("Heat");
  if (EXPLOSIVE_TYPES.has(pt)) tags.push("Explosive");
  if (ANIMAL_TYPES.has(pt)) tags.push("Animal");
  if ((flags & 0x0400) !== 0 || (flags & 0x0200) !== 0) tags.push("Flippable");
  if (ROTATE_TYPES.has(pt)) tags.push("Rotatable");
  if ((flags2 & 0x0080) !== 0 || (flags2 & 0x0100) !== 0) tags.push("Resizable");
  if ((flags3 & 0x0400) !== 0) tags.push("Programmable");
  if ((flags3 & 0x1000) !== 0) tags.push("Scenery");
  return tags;
}

export function setLocalizedCatalog(json: string): void {
  try {
    const raw = JSON.parse(json) as RawPartMeta[];
    catalogMap.clear();
    for (const r of raw) {
      const cat = CATEGORY_MAP.get(r.type) ?? (r.flags3 & 0x1000 ? "Scenery & Holiday" : "Gadgets & Traps");
      const name = r.name && !r.name.startsWith("Part ") ? r.name : DEFAULT_NAMES[r.type] ?? r.name ?? `Part ${r.type}`;
      const infoClean = (r.info || "").replace(/\s+/g, " ").trim();
      const summary = TIPS[r.type] || infoClean || `Interactive part type #${r.type}.`;
      catalogMap.set(r.type, {
        type: r.type,
        name,
        category: cat,
        summary,
        tags: deriveTags(r.type, r.flags, r.flags2, r.flags3),
        flags: r.flags,
        flags2: r.flags2,
        flags3: r.flags3,
      });
    }
  } catch {
    // keep fallbacks
  }
}

export function getPartEntry(partType: number): PartCatalogEntry {
  const existing = catalogMap.get(partType);
  if (existing) return existing;
  return {
    type: partType,
    name: DEFAULT_NAMES[partType] ?? `Part ${partType}`,
    category: CATEGORY_MAP.get(partType) ?? "Gadgets & Traps",
    summary: TIPS[partType] ?? `Interactive part type #${partType}.`,
    tags: deriveTags(partType, 0, 0, 0),
    flags: 0,
    flags2: 0,
    flags3: 0,
  };
}

export function getWorkshopCatalogEntries(): PartCatalogEntry[] {
  const out: PartCatalogEntry[] = [];
  for (let pt = 0; pt < 149; pt++) {
    if (HIDDEN_WORKSHOP_TYPES.has(pt)) continue;
    const entry = catalogMap.get(pt);
    if (!entry) continue;
    // Skip unnamed placeholder slots that aren't in DEFAULT_NAMES or CATEGORY_MAP.
    if (!DEFAULT_NAMES[pt] && !CATEGORY_MAP.has(pt) && entry.name.startsWith("Part ")) continue;
    out.push(entry);
  }
  return out;
}

export function clearIconCache(): void {
  iconCache.clear();
}

export function getPartIconDataUrl(
  partType: number,
  size: number,
  renderRgba: (pt: number, sz: number) => Uint8Array
): string {
  const key = `${partType}:${size}`;
  const cached = iconCache.get(key);
  if (cached) return cached;
  try {
    const rgba = renderRgba(partType, size);
    if (rgba.length !== size * size * 4) return "";
    const canvas = document.createElement("canvas");
    canvas.width = size;
    canvas.height = size;
    const ctx = canvas.getContext("2d");
    if (!ctx) return "";
    const img = ctx.createImageData(size, size);
    img.data.set(rgba);
    ctx.putImageData(img, 0, 0);
    const url = canvas.toDataURL("image/png");
    iconCache.set(key, url);
    return url;
  } catch {
    return "";
  }
}
