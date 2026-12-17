// The scene of the map: the chart of the server as a tree with places in map
// units, what is shown at a camera, and the hit test (okf/architecture/map.md).
// Every number comes from the admin panel (`map.*`), handed in as `numbers`.

export const PAIR = 1 + 1;
export const HALF = 1 / PAIR;

/** `gal`, `sys`, `planet` or the kind of a mark a system adds (`battle`, …). */
export type Kind = string;

/** One object as the server sends it (polis_core::chart::ChartObject). */
export interface ChartObject {
    kind: Kind;
    path: string;
    parent: string | null;
    pos_x: number;
    pos_y: number;
    radius: number;
    extent: number;
    orbit: number;
    angle_step: number;
    name: string;
    owned: boolean;
    known: boolean;
}

/** The map of the player and the numbers of the map. */
export interface Chart {
    objects: ChartObject[];
    home: string | null;
    angle_steps: number;
    numbers: Record<string, number>;
}

/** An object placed in the scene. */
export interface Body {
    target: string;
    object: ChartObject;
    posX: number;
    posY: number;
    depth: number;
    children: Body[];
    parent: Body | null;
    /** The smallest distance between two of its children (map units). */
    childGap: number;
}

export interface Scene {
    roots: Body[];
    byTarget: Map<string, Body>;
    /** The path of the home world, or null. */
    home: string | null;
    /** The targets of the home world and its ancestors. */
    homeChain: Set<string>;
}

/** What the map shows of one body at the camera now. */
export interface Shown {
    body: Body;
    screenX: number;
    screenY: number;
    /** The drawn radius of the body (px). */
    drawn: number;
    /** The radius of what belongs to it (px). */
    reach: number;
    alpha: number;
    /** What it means to the player at this view, 0 to 1 (Q-05): the home
     * chain and the own are 1, the rest is context that steps forward as it
     * opens or the view centre comes near. */
    prominence: number;
    /** How far its children are blended in, 0 to 1. */
    opened: number;
    /** The radius in which a click hits it (px); 0 when it is no target. */
    hit: number;
}

/** The view of the camera: centre (map units), scale (px per unit), size (px). */
export interface View {
    centerX: number;
    centerY: number;
    scale: number;
    width: number;
    height: number;
}

/** The numbers of the map by their code in params.toml. */
export class Numbers {
    private readonly values: Record<string, number>;

    constructor(values: Record<string, number>) {
        this.values = values;
    }

    get(code: string): number {
        const value = this.values[`map.${code}`];
        if (value === undefined) throw new Error(`Zahl map.${code} fehlt`);
        return value;
    }
}

export function targetOf(object: ChartObject): string {
    return `${object.kind}:${object.path}`;
}

/** Builds the tree; a world lies on its orbit around the star. */
export function buildScene(chart: Chart): Scene {
    const byKey = new Map<string, Body>();
    const byTarget = new Map<string, Body>();
    const roots: Body[] = [];
    const turn = (Math.PI * PAIR) / Math.max(chart.angle_steps, 1);
    for (const object of chart.objects) {
        const parent = object.parent === null ? null : (byKey.get(object.parent) ?? null);
        const angle = object.angle_step * turn;
        const body: Body = {
            target: targetOf(object),
            object,
            posX: object.pos_x + object.orbit * Math.cos(angle),
            posY: object.pos_y + object.orbit * Math.sin(angle),
            depth: parent ? parent.depth + 1 : 0,
            children: [],
            parent,
            childGap: Infinity,
        };
        if (parent) parent.children.push(body);
        else roots.push(body);
        byKey.set(object.path, body);
        byTarget.set(body.target, body);
    }
    for (const body of byTarget.values()) body.childGap = smallestGap(body.children);
    const homeChain = new Set<string>();
    const homeBody = chart.home ? byTarget.get(`planet:${chart.home}`) : undefined;
    for (let ancestor = homeBody ?? null; ancestor; ancestor = ancestor.parent) homeChain.add(ancestor.target);
    return { roots, byTarget, home: chart.home, homeChain };
}

function smallestGap(children: Body[]): number {
    let smallest = Infinity;
    children.forEach((one, index) => {
        for (const other of children.slice(index + 1)) {
            smallest = Math.min(smallest, Math.hypot(one.posX - other.posX, one.posY - other.posY));
        }
    });
    return smallest;
}

/** The scale at which `body`'s children are fully blended in. */
export function openScale(body: Body, numbers: Numbers): number {
    return fullPx(numbers) / Math.max(body.object.extent, 1);
}

/** Where a layer is fully there: at least twice its start, so that its
 * opacity changes by at most 0.2 per zoom step of 1.1 (rule D13). */
export function fullPx(numbers: Numbers): number {
    return Math.max(numbers.get('reveal_full_px'), PAIR * numbers.get('reveal_px'));
}

/** The focus weight of a body: 1 where its circle holds the view centre, a
 * ramp over reach / distance from one half to one before that. */
export function focusOf(reach: number, distance: number): number {
    if (distance <= 0) return 1;
    return ramp(reach / distance, HALF, 1);
}

function ramp(value: number, from: number, until: number): number {
    if (until <= from) return value >= from ? 1 : 0;
    return Math.min(Math.max((value - from) / (until - from), 0), 1);
}

/** Everything the camera shows, parents before children, with hit radii. */
export function collect(scene: Scene, view: View, numbers: Numbers, touch: boolean): Shown[] {
    const shown: Shown[] = [];
    const reveal = numbers.get('reveal_px');
    const full = fullPx(numbers);
    const context = numbers.get('context_permille') / 1000;
    const smallest = numbers.get(touch ? 'hit_min_touch_px' : 'hit_min_px') * HALF;
    const hide = numbers.get('hide_px');
    const dotPx = numbers.get('dot_px');
    const visit = (body: Body, alpha: number) => {
        const screenX = (body.posX - view.centerX) * view.scale + view.width * HALF;
        const screenY = (body.posY - view.centerY) * view.scale + view.height * HALF;
        const reach = body.object.extent * view.scale;
        const outside =
            screenX + reach < 0 || screenY + reach < 0 || screenX - reach > view.width || screenY - reach > view.height;
        if (outside) return;
        const region = body.object.kind === 'gal';
        const drawn = region ? reach : Math.max(body.object.radius * view.scale, dotPx);
        const opened = body.children.length ? ramp(reach, reveal, full) : 0;
        const distance = Math.hypot(screenX - view.width * HALF, screenY - view.height * HALF);
        const important = scene.homeChain.has(body.target) || (body.object.owned && !isMark(body.object));
        const prominence = important ? 1 : context + (1 - context) * Math.max(opened, focusOf(reach, distance));
        const target = alpha > 0 && reach < hide && !(region && opened >= 1);
        shown.push({
            body,
            screenX,
            screenY,
            drawn,
            reach,
            alpha,
            prominence,
            opened,
            hit: target ? Math.max(drawn, smallest) : 0,
        });
        if (opened > 0) for (const child of body.children) visit(child, alpha * opened);
    };
    for (const root of scene.roots) visit(root, 1);
    return shown;
}

/** Whether an object is a mark a system added, not part of the universe. */
export function isMark(object: ChartObject): boolean {
    return object.kind !== 'gal' && object.kind !== 'sys' && object.kind !== 'planet';
}

/** The main object of a view: the deepest target whose circle holds the view
 * centre; else the most prominent target, then the nearest, then the
 * shallowest; null without targets. */
export function mainObject(shown: Shown[], view: View): Shown | null {
    const middleX = view.width * HALF;
    const middleY = view.height * HALF;
    let holding: Shown | null = null;
    let best: Shown | null = null;
    let bestDistance = Infinity;
    for (const entry of shown) {
        if (entry.hit <= 0) continue;
        const distance = Math.hypot(entry.screenX - middleX, entry.screenY - middleY);
        if (distance <= entry.reach && (!holding || entry.body.depth > holding.body.depth)) holding = entry;
        const better =
            !best ||
            entry.prominence > best.prominence ||
            (entry.prominence === best.prominence &&
                (distance < bestDistance || (distance === bestDistance && entry.body.depth < best.body.depth)));
        if (better) {
            best = entry;
            bestDistance = distance;
        }
    }
    return holding ?? best;
}

/** The target under a point: of the stars and worlds whose hit radius holds
 * the point the deepest, then the nearest; a mark wins where it is nearer. */
export function hitTest(shown: Shown[], pointX: number, pointY: number): Shown | null {
    let best: Shown | null = null;
    let bestDistance = Infinity;
    for (const entry of shown) {
        if (entry.hit <= 0) continue;
        const distance = Math.hypot(entry.screenX - pointX, entry.screenY - pointY);
        if (distance > entry.hit) continue;
        // Among the stars and worlds the deeper object wins, then the nearer
        // one. A mark of a system (a battle, a ring) lies beside them and
        // wins only where it is the nearer one, whatever its depth.
        const mixed = best !== null && isMark(entry.body.object) !== isMark(best.body.object);
        const deeper = !best || (!mixed && entry.body.depth > best.body.depth);
        const same = best !== null && !mixed && entry.body.depth === best.body.depth;
        if (deeper || ((same || mixed) && distance < bestDistance)) {
            best = entry;
            bestDistance = distance;
        }
    }
    return best;
}

/** The view levels a flight can end in. */
export type Level = 'universum' | 'galaxie' | 'system' | 'welt';

const LEVELS: Level[] = ['galaxie', 'system', 'welt'];

/** Where the camera goes to show `body` at `level`: centred on the body, the
 * level's object filling the view, zoomed at least so far that its children
 * are blended in and, in a galaxy, neighbouring systems keep the smallest
 * field of rule D26 apart. */
export function viewFor(
    scene: Scene,
    body: Body,
    level: Level | undefined,
    view: View,
    numbers: Numbers,
    touch: boolean,
): { centerX: number; centerY: number; scale: number } {
    const half = Math.min(view.width, view.height) * HALF - numbers.get('margin_px');
    const limits = scaleLimits(numbers);
    if (level === 'universum') return fitAll(scene, view, numbers);
    const depth = level ? LEVELS.indexOf(level) : body.depth;
    let frame: Body = body;
    while (frame.depth > depth && frame.parent) frame = frame.parent;
    let scale = Math.max(half, 1) / Math.max(frame.object.extent, 1);
    if (frame.children.length) scale = Math.max(scale, openScale(frame, numbers));
    if (Number.isFinite(frame.childGap)) {
        const field = numbers.get(touch ? 'hit_min_touch_px' : 'hit_min_px');
        scale = Math.max(scale, field / frame.childGap);
    }
    return { centerX: body.posX, centerY: body.posY, scale: clamp(scale, limits) };
}

export function scaleLimits(numbers: Numbers): [number, number] {
    return [1 / numbers.get('view_widest_units_per_px'), numbers.get('view_closest_px_per_unit')];
}

export function clamp(value: number, [lowest, highest]: [number, number]): number {
    return Math.min(Math.max(value, lowest), highest);
}

/** The view that shows the whole universe. */
export function fitAll(
    scene: Scene,
    view: View,
    numbers: Numbers,
): { centerX: number; centerY: number; scale: number } {
    let left = Infinity;
    let right = -Infinity;
    let upper = Infinity;
    let bottom = -Infinity;
    for (const root of scene.roots) {
        left = Math.min(left, root.posX - root.object.extent);
        right = Math.max(right, root.posX + root.object.extent);
        upper = Math.min(upper, root.posY - root.object.extent);
        bottom = Math.max(bottom, root.posY + root.object.extent);
    }
    if (!Number.isFinite(left)) return { centerX: 0, centerY: 0, scale: 1 };
    const margin = numbers.get('margin_px') * PAIR;
    const scale = Math.min(
        Math.max(view.width - margin, 1) / Math.max(right - left, 1),
        Math.max(view.height - margin, 1) / Math.max(bottom - upper, 1),
    );
    return {
        centerX: (left + right) * HALF,
        centerY: (upper + bottom) * HALF,
        scale: clamp(scale, scaleLimits(numbers)),
    };
}
