// Renders the backgrounds of the settings app: one view of space for each
// star system. Everything is computed, so the pictures are our own work and
// contain no game assets.
//
//   node tools/backdrops/render.mjs <output folder> [width] [scene ...]
//
// Writes PNG files. The app uses them as WebP with quality 80, in
// apps/settings/src/assets/backdrops.
import { mkdirSync, writeFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { join } from "node:path";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { deflateSync } from "node:zlib";

const ASPECT = 2.25;

// ---------------------------------------------------------------- vectors

const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
const unit = (a) => mul(a, 1 / Math.hypot(a[0], a[1], a[2]));
const mix = (a, b, k) => [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
const clamp = (v, low = 0, high = 1) => Math.min(high, Math.max(low, v));
const smooth = (low, high, v) => {
  const k = clamp((v - low) / (high - low));
  return k * k * (3 - 2 * k);
};

/** Distances at which a ray enters and leaves a sphere, or null. */
function through(origin, direction, center, radius) {
  const offset = sub(origin, center);
  const b = dot(offset, direction);
  const root = b * b - dot(offset, offset) + radius * radius;
  return root < 0 ? null : [-b - Math.sqrt(root), -b + Math.sqrt(root)];
}

// ------------------------------------------------------------------ noise

function random(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let n = Math.imul(state ^ (state >>> 15), state | 1);
    n ^= n + Math.imul(n ^ (n >>> 7), n | 61);
    return ((n ^ (n >>> 14)) >>> 0) / 4294967296;
  };
}

const table = new Uint8Array(512);
{
  const next = random(2956);
  const values = Array.from({ length: 256 }, (_, i) => i);
  for (let i = 255; i > 0; i--) {
    const j = Math.floor(next() * (i + 1));
    [values[i], values[j]] = [values[j], values[i]];
  }
  for (let i = 0; i < 512; i++) table[i] = values[i & 255];
}

function slope(hash, x, y, z) {
  const h = hash & 15;
  const u = h < 8 ? x : y;
  const v = h < 4 ? y : h === 12 || h === 14 ? x : z;
  return (h & 1 ? -u : u) + (h & 2 ? -v : v);
}

/** Gradient noise, about -1 to 1. */
function noise(x, y, z) {
  const fx = Math.floor(x), fy = Math.floor(y), fz = Math.floor(z);
  const X = fx & 255, Y = fy & 255, Z = fz & 255;
  x -= fx; y -= fy; z -= fz;
  const u = x * x * x * (x * (x * 6 - 15) + 10);
  const v = y * y * y * (y * (y * 6 - 15) + 10);
  const w = z * z * z * (z * (z * 6 - 15) + 10);
  const A = table[X] + Y, B = table[X + 1] + Y;
  const AA = table[A] + Z, AB = table[A + 1] + Z, BA = table[B] + Z, BB = table[B + 1] + Z;
  const near = (a, b, dy, dz) => {
    const left = slope(table[a], x, y - dy, z - dz);
    return left + u * (slope(table[b], x - 1, y - dy, z - dz) - left);
  };
  const front = near(AA, BA, 0, 0), frontTop = near(AB, BB, 1, 0);
  const back = near(AA + 1, BA + 1, 0, 1), backTop = near(AB + 1, BB + 1, 1, 1);
  const low = front + v * (frontTop - front), high = back + v * (backTop - back);
  return low + w * (high - low);
}

function layers(p, scale, octaves, gain = 0.5) {
  let sum = 0, weight = 1, total = 0;
  for (let i = 0; i < octaves; i++) {
    sum += weight * noise(p[0] * scale + i * 17.3, p[1] * scale - i * 9.1, p[2] * scale + i * 4.7);
    total += weight;
    weight *= gain;
    scale *= 2.03;
  }
  return sum / total;
}

/** Sharp crests instead of soft hills, 0 to 1. */
function ridges(p, scale, octaves) {
  let sum = 0, weight = 1, total = 0;
  for (let i = 0; i < octaves; i++) {
    const n = 1 - Math.abs(noise(p[0] * scale + i * 7.7, p[1] * scale + i * 3.1, p[2] * scale - i * 5.9));
    sum += weight * n * n;
    total += weight;
    weight *= 0.5;
    scale *= 2.1;
  }
  return sum / total;
}

/** Moves a point along slow noise, which draws clouds and gas into swirls. */
function swirl(p, scale, amount) {
  return [
    p[0] + amount * layers(p, scale, 3),
    p[1] + amount * layers([p[1] + 5.2, p[2] + 1.3, p[0]], scale, 3),
    p[2] + amount * layers([p[2] - 3.7, p[0] + 8.1, p[1]], scale, 3),
  ];
}

// ------------------------------------------------------------ sky and sun

function starField(seed, count) {
  const next = random(seed);
  const cells = new Map();
  for (let i = 0; i < count; i++) {
    const star = {
      x: (next() * 2 - 1) * ASPECT,
      y: next() * 2 - 1,
      power: 0.05 + 1.5 * next() ** 9 + 0.35 * next() ** 3,
      warm: next(),
    };
    const key = `${Math.floor(star.x * 20)},${Math.floor(star.y * 20)}`;
    cells.set(key, [...(cells.get(key) ?? []), star]);
  }
  return (x, y) => {
    let color = [0, 0, 0];
    const cx = Math.floor(x * 20), cy = Math.floor(y * 20);
    for (let i = -1; i <= 1; i++) {
      for (let j = -1; j <= 1; j++) {
        for (const star of cells.get(`${cx + i},${cy + j}`) ?? []) {
          const distance = (x - star.x) ** 2 + (y - star.y) ** 2;
          const light = star.power * (Math.exp(-distance / 1.6e-6) + 0.02 * star.power * Math.exp(-distance / 6e-5));
          color = add(color, mul(mix([0.7, 0.85, 1.15], [1.15, 0.92, 0.72], star.warm), light));
        }
      }
    }
    return color;
  };
}

// ----------------------------------------------------------------- planet

/** Light scattered by the air along a ray, and how much passes through. */
function air(origin, direction, center, sun, look) {
  const outer = 1 + look.height * 6;
  const span = through(origin, direction, center, outer);
  if (!span || span[1] < 0) return null;
  const ground = through(origin, direction, center, 1);
  const start = Math.max(span[0], 0);
  const end = ground && ground[0] > 0 ? ground[0] : span[1];
  const steps = 18, length = (end - start) / steps;
  const angle = dot(direction, sun);
  const clear = 0.0597 * (1 + angle * angle);
  const g = 0.72;
  const haze = (0.0796 * (1 - g * g)) / (1 + g * g - 2 * g * angle) ** 1.5;
  let depth = 0;
  let light = [0, 0, 0];
  for (let i = 0; i < steps; i++) {
    const p = sub(add(origin, mul(direction, start + length * (i + 0.5))), center);
    const density = Math.exp(-(Math.hypot(...p) - 1) / look.height) * length;
    depth += density;
    // The way of the light through the air to this point.
    const far = through(p, sun, [0, 0, 0], outer)[1];
    const closest = Math.hypot(...sub(p, mul(sun, dot(p, sun))));
    const shadow = dot(p, sun) > 0 ? 1 : smooth(0.985, 1.012, closest);
    if (shadow === 0) continue;
    let above = 0;
    for (let j = 0; j < 7; j++) {
      const q = add(p, mul(sun, (far * (j + 0.5)) / 7));
      above += Math.exp(-Math.max(0, Math.hypot(...q) - 1) / look.height) * (far / 7);
    }
    for (let c = 0; c < 3; c++) {
      const blocked = Math.exp(-(look.air[c] + look.haze) * (depth + above));
      light[c] += shadow * density * blocked * (look.air[c] * clear + look.haze * haze * look.hazeColor[c]);
    }
  }
  return { light: mul(light, look.sun), pass: look.air.map((a) => Math.exp(-(a + look.haze) * depth)) };
}

function planet(origin, direction, center, sun, look) {
  const hit = through(origin, direction, center, 1);
  const veil = air(origin, direction, center, sun, look);
  let color = null;
  if (hit && hit[0] > 0) {
    const normal = sub(add(origin, mul(direction, hit[0])), center);
    color = look.surface(normal, sun, direction);
  }
  return { color, veil };
}

// ----------------------------------------------------------------- scenes

const FOCAL = 2;
const ray = (x, y) => unit([x, y, FOCAL]);

function stanton() {
  const stars = starField(7, 2600);
  const center = mul(unit([0.95, -1.3, FOCAL]), 1.36);
  const sun = unit([0.86, 0.62, -0.22]);
  const look = {
    height: 0.0085,
    air: [2.4, 7.6, 18.5],
    haze: 1.1,
    hazeColor: [1, 0.96, 0.9],
    sun: 13,
    surface(n, light, direction) {
      const day = dot(n, light);
      const lit = smooth(-0.04, 0.28, day) * (0.25 + 0.75 * clamp(day));
      const ground = layers(swirl(n, 2.1, 0.25), 2.3, 7, 0.55);
      const land = smooth(0.02, 0.07, ground);
      const height = layers(n, 14, 5, 0.6);
      let color = mix([0.006, 0.045, 0.1], [0.012, 0.09, 0.15], smooth(-0.16, 0.03, ground));
      color = mix(color, mix([0.05, 0.085, 0.07], [0.17, 0.15, 0.12], clamp(0.5 + height * 1.4)), land);
      color = mix(color, [0.5, 0.6, 0.68], land * smooth(0.14, 0.32, ground + height * 0.14));
      color = mul(color, 1.5 * lit);
      const mirror = sub(direction, mul(n, 2 * dot(direction, n)));
      color = add(color, mul([1, 0.93, 0.8], (1 - land) * lit * 0.9 * clamp(dot(mirror, light)) ** 60));
      const flow = swirl(swirl(n, 2.4, 0.3), 7, 0.06);
      const cloud = (p) => smooth(-0.01, 0.3, layers(p, 4.4, 9, 0.6) + 0.2 * layers(n, 1.9, 3));
      const cover = cloud(flow);
      const shade = cloud(add(flow, mul(light, 0.012)));
      color = mul(color, 1 - 0.55 * shade * (1 - cover));
      color = mix(color, mul([0.86, 0.92, 1], lit * (1.15 - 0.55 * shade)), cover * 0.94);
      // Settlements on the night side.
      const night = smooth(0.08, -0.12, day) * land * (1 - cover * 0.8);
      if (night > 0) {
        const streets = smooth(0.1, 0.45, layers(n, 60, 3)) * ridges(n, 34, 2) ** 9;
        const towns = smooth(0.05, 0.4, layers(n, 11, 3)) * (0.12 + 3.2 * streets);
        color = add(color, mul([1, 0.6, 0.27], night * towns * 0.8));
      }
      return add(color, mul([0.004, 0.012, 0.022], 1 + cover));
    },
  };
  const moon = { center: [1.74, 0.875], radius: 0.046 };
  return (x, y) => {
    const direction = ray(x, y);
    let color = add(stars(x, y), [0.0025, 0.007, 0.012]);
    const band = layers(swirl([x * 0.6, y - x * 0.35, 3], 1.4, 0.6), 1.2, 6, 0.55);
    color = add(color, mul([0.012, 0.045, 0.075], clamp(band * 1.4 + 0.25) ** 2));
    const mx = (x - moon.center[0]) / moon.radius, my = (y - moon.center[1]) / moon.radius;
    const inside = mx * mx + my * my;
    if (inside < 1.1) {
      const n = [mx, my, -Math.sqrt(Math.max(0, 1 - inside))];
      const bump = layers(n, 3, 6, 0.6);
      const tone = (0.22 + 0.16 * bump) * clamp(dot(n, sun) + bump * 0.18 + 0.05);
      color = mix(color, mul([0.95, 0.97, 1], tone * 2), smooth(1.03, 0.97, inside));
    }
    const { color: ground, veil } = planet([0, 0, 0], direction, center, sun, look);
    if (ground) color = ground;
    return veil ? add([color[0] * veil.pass[0], color[1] * veil.pass[1], color[2] * veil.pass[2]], veil.light) : color;
  };
}

function pyro() {
  const stars = starField(21, 1800);
  const center = mul(unit([-0.2, -1.75, FOCAL]), 1.42);
  const star = { x: 1.6, y: 0.62, radius: 0.28 };
  const sun = unit([star.x, star.y, FOCAL * 0.86]);
  const look = {
    height: 0.009,
    air: [10, 4.2, 1.7],
    haze: 2.6,
    hazeColor: [1, 0.42, 0.16],
    sun: 10,
    surface(n, light) {
      const day = dot(n, light);
      const lit = smooth(-0.03, 0.3, day);
      const rough = layers(swirl(n, 3, 0.2), 5, 8, 0.6);
      let color = mix([0.06, 0.024, 0.014], [0.42, 0.17, 0.08], clamp(0.5 + rough * 1.5));
      color = mul(color, lit * (1 + 2.2 * (rough - layers(swirl(add(n, mul(light, 0.01)), 3, 0.2), 5, 8, 0.6)) * 6));
      const crack = ridges(swirl(n, 5, 0.05), 9, 5) ** 22 * smooth(0, 0.35, layers(n, 3.1, 4));
      return add(color.map((c) => Math.max(0.003, c)), mul([1.7, 0.33, 0.05], crack * 9 * (1 - 0.7 * lit)));
    },
  };
  return (x, y) => {
    let color = add(mul(stars(x, y), 0.8), [0.009, 0.0045, 0.004]);
    const gas = layers(swirl([x * 0.55, y * 0.9, 1.5], 1.1, 0.9), 1.3, 7, 0.55);
    color = add(color, mul([0.16, 0.038, 0.016], clamp(gas * 1.5 + 0.3) ** 2.4));
    const dx = (x - star.x) / star.radius, dy = (y - star.y) / star.radius;
    const distance = Math.hypot(dx, dy);
    // The corona: streams of gas that get longer where the star flares.
    const round = [dx / distance, dy / distance, 0];
    const stream = layers(swirl([round[0] * 1.6, round[1] * 1.6, distance * 0.3], 2, 0.35), 2.6, 6, 0.6);
    const reach = 1 + 1.1 * clamp(stream + 0.28);
    const outside = Math.max(0, distance - 1);
    color = add(color, mul([1.5, 0.42, 0.1], 0.85 * Math.exp(-outside / (0.16 * reach))));
    color = add(color, mul([0.9, 0.22, 0.05], 0.3 * Math.exp(-outside / (0.75 * reach))));
    const arc = ridges(swirl([dx * 1.3, dy * 1.3, 4], 1.7, 0.45), 1.5, 4) ** 7;
    color = add(color, mul([2.2, 0.5, 0.1], arc * 1.6 * Math.exp(-outside / 0.2) * smooth(0.96, 1.04, distance)));
    if (distance < 1.02) {
      const n = [dx, dy, -Math.sqrt(Math.max(0, 1 - distance * distance))];
      const boil = ridges(swirl(n, 3.2, 0.3), 4.2, 6);
      const spots = smooth(0.12, 0.42, layers(swirl(n, 2, 0.4), 2.1, 4));
      const edge = 0.45 + 0.55 * Math.abs(n[2]) ** 0.6;
      const heat = clamp((0.35 + 0.9 * boil ** 2.2) * edge * (1 - 0.72 * spots), 0, 1.3);
      const face = mix([1.5, 0.2, 0.025], [3.4, 1.75, 0.62], heat ** 1.6);
      color = mix(color, mul(face, 0.35 + 1.25 * heat), smooth(1.012, 0.985, distance));
    }
    const { color: ground, veil } = planet([0, 0, 0], ray(x, y), center, sun, look);
    if (ground) color = ground;
    return veil ? add([color[0] * veil.pass[0], color[1] * veil.pass[1], color[2] * veil.pass[2]], veil.light) : color;
  };
}

function nyx() {
  const stars = starField(43, 3000);
  const next = random(1187);
  const star = { x: 1.52, y: 0.68 };
  const rocks = [
    { x: 1.82, y: 0.12, r: 0.3, far: 0.05 },
    { x: 0.62, y: 0.52, r: 0.12, far: 0.3 },
    { x: -0.42, y: -0.28, r: 0.21, far: 0.15 },
    { x: 0.55, y: -0.62, r: 0.36, far: 0 },
    { x: -1.75, y: -0.75, r: 0.3, far: 0.1 },
  ];
  // A belt of smaller rocks that thins out into the distance.
  for (let i = 0; i < 420; i++) {
    const along = next() * 2 - 1;
    const far = 0.35 + 0.6 * next() ** 0.7;
    const x = along * ASPECT * 1.05;
    const spread = (next() + next() + next() - 1.5) * 0.62;
    rocks.push({ x, y: -0.02 + 0.24 * along + spread * (1.25 - far), r: 0.05 * (1.02 - far) * (0.35 + 1.4 * next() ** 3) + 0.0022, far });
  }
  rocks.forEach((rock, i) => {
    rock.seed = i * 3.17 + 1;
    rock.stretch = [0.75 + 0.5 * next(), 0.7 + 0.45 * next(), 0.8 + 0.4 * next()];
    rock.turn = next() * 3.14;
  });
  rocks.sort((a, b) => b.far - a.far);

  const haze = (x, y) => {
    const p = swirl([x * 0.62, y * 0.85, 7.3], 1.05, 0.95);
    const cloud = layers(p, 1.35, 8, 0.56);
    const dust = smooth(0, 0.4, layers(swirl([x * 0.8, y, 2.2], 1.6, 0.6), 1.7, 7, 0.56));
    const tone = layers([x * 0.5, y * 0.6, 11], 0.9, 3);
    const near = Math.exp(-(((x - star.x) / 0.95) ** 2 + ((y - star.y) / 0.7) ** 2));
    const color = mix([0.085, 0.07, 0.3], [0.03, 0.2, 0.28], clamp(0.5 + tone * 1.6));
    return mul(mix(color, [0.34, 0.33, 0.62], near * 0.75), (clamp(cloud * 1.25 + 0.36) ** 2 * 0.9 + near * 0.24) * (1 - 0.78 * dust));
  };

  const shape = (rock, p, fine) => {
    const c = Math.cos(rock.turn), s = Math.sin(rock.turn);
    const q = [(p[0] * c - p[1] * s) / rock.stretch[0], (p[0] * s + p[1] * c) / rock.stretch[1], p[2] / rock.stretch[2]];
    const moved = [q[0] + rock.seed, q[1] - rock.seed * 0.7, q[2] + rock.seed * 0.3];
    const facets = ridges(moved, 0.95, 2);
    return Math.hypot(...q) - 0.62 - 0.34 * facets - 0.2 * layers(moved, 1.7, fine, 0.52);
  };

  function rockAt(rock, x, y, below) {
    const px = (x - rock.x) / rock.r, py = (y - rock.y) / rock.r;
    if (px * px + py * py > 2.6) return below;
    const detail = rock.r > 0.1 ? 8 : rock.r > 0.02 ? 5 : 3;
    let z = -1.7, gap = 1, closest = 1;
    for (let i = 0; i < 64 && z < 1.7; i++) {
      gap = shape(rock, [px, py, z], detail);
      closest = Math.min(closest, gap);
      if (gap < 0.004) break;
      z += Math.max(0.006, gap * 0.55);
    }
    const pixel = 0.0011 / rock.r;
    if (gap >= 0.004 && closest > pixel) return below;
    const p = [px, py, z], e = Math.max(0.004, pixel * 0.7);
    const here = shape(rock, p, detail);
    const n = unit([
      shape(rock, [px + e, py, z], detail) - here,
      shape(rock, [px, py + e, z], detail) - here,
      shape(rock, [px, py, z + e], detail) - here,
    ]);
    const light = unit([star.x - rock.x, star.y - rock.y, 0.12 + rock.far * 0.5]);
    const ice = smooth(0.05, 0.5, layers([px + rock.seed, py, z], 2.4, 5) + n[1] * 0.3);
    const stone = mix([0.11, 0.105, 0.14], [0.42, 0.5, 0.66], ice);
    let color = mul(stone, 2.6 * clamp(dot(n, light)));
    color = add(color, mul([0.026, 0.034, 0.075], 0.55 + 0.45 * n[1]));
    color = add(color, mul([0.2, 0.24, 0.42], clamp(1 + n[2]) ** 5 * clamp(dot(n, light) + 0.35) * 0.9));
    color = mix(color, add(mul(haze(x, y), 1.5), [0.012, 0.016, 0.04]), rock.far * 0.82);
    const cover = gap < 0.004 ? 1 : 1 - closest / pixel;
    return mix(below, color, cover);
  }

  return (x, y) => {
    const cloud = haze(x, y);
    const veiled = 1 - clamp((cloud[0] + cloud[1] + cloud[2]) * 1.6, 0, 0.75);
    let color = add(add(mul(stars(x, y), veiled), cloud), [0.004, 0.006, 0.014]);
    const dx = x - star.x, dy = y - star.y, distance = Math.hypot(dx, dy);
    const glow = 5 * Math.exp(-((distance / 0.024) ** 2)) + 0.5 * Math.exp(-distance / 0.05) + 0.12 * Math.exp(-distance / 0.26);
    color = add(color, mul([0.86, 0.92, 1.15], glow));
    for (const rock of rocks) color = rockAt(rock, x, y, color);
    return color;
  };
}

const scenes = { stanton, pyro, nyx };

// ----------------------------------------------------------------- output

/** Film curve: soft highlights, colors stay rich in the dark. */
const film = (v) => clamp((v * (2.51 * v + 0.03)) / (v * (2.43 * v + 0.59) + 0.14));
const screen = (v) => (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);

function renderRows({ scene, width, height, first, step }) {
  const color = scenes[scene]();
  const grain = random(first + 99);
  for (let row = first; row < height; row += step) {
    const line = new Uint8Array(width * 3);
    for (let column = 0; column < width; column++) {
      const sum = [0, 0, 0];
      for (const [ox, oy] of [[0.25, 0.25], [0.75, 0.75]]) {
        const pixel = color(((column + ox) / width) * 2 * ASPECT - ASPECT, 1 - ((row + oy) / height) * 2);
        for (let c = 0; c < 3; c++) sum[c] += film(Math.max(0, pixel[c])) / 2;
      }
      // A little grain keeps dark gradients free of bands.
      const speck = (grain() - grain()) * 1.1;
      for (let c = 0; c < 3; c++) line[column * 3 + c] = clamp(Math.round(screen(sum[c]) * 255 + speck), 0, 255);
    }
    parentPort.postMessage({ row, line });
  }
}

function png(width, height, pixels) {
  const crcTable = Array.from({ length: 256 }, (_, n) => {
    for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1;
    return n >>> 0;
  });
  const chunk = (name, data) => {
    const body = Buffer.concat([Buffer.from(name, "latin1"), data]);
    let crc = 0xffffffff;
    for (const byte of body) crc = crcTable[(crc ^ byte) & 255] ^ (crc >>> 8);
    const out = Buffer.alloc(body.length + 8);
    out.writeUInt32BE(data.length, 0);
    body.copy(out, 4);
    out.writeUInt32BE((crc ^ 0xffffffff) >>> 0, body.length + 4);
    return out;
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const rows = Buffer.alloc((width * 3 + 1) * height);
  for (let y = 0; y < height; y++) rows.set(pixels.subarray(y * width * 3, (y + 1) * width * 3), y * (width * 3 + 1) + 1);
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(rows)),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

async function render(scene, width, folder) {
  const height = Math.round(width / ASPECT);
  const pixels = new Uint8Array(width * height * 3);
  // Half of the processor stays free for other programs.
  const step = Math.max(1, Math.floor(availableParallelism() / 2));
  await Promise.all(
    Array.from({ length: step }, (_, first) =>
      new Promise((resolve, reject) => {
        const worker = new Worker(new URL(import.meta.url), { workerData: { scene, width, height, first, step } });
        worker.on("message", ({ row, line }) => pixels.set(line, row * width * 3));
        worker.on("error", reject);
        worker.on("exit", resolve);
      }),
    ),
  );
  writeFileSync(join(folder, `${scene}.png`), png(width, height, pixels));
}

if (isMainThread) {
  const [folder, width = "2560", ...names] = process.argv.slice(2);
  if (!folder) throw new Error("Usage: node render.mjs <output folder> [width] [scene ...]");
  mkdirSync(folder, { recursive: true });
  for (const name of names.length ? names : Object.keys(scenes)) await render(name, Number(width), folder);
} else {
  renderRows(workerData);
}
