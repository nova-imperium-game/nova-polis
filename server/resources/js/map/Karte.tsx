// The map of the game (A2, okf/architecture/map.md): WebGL for the bodies, a
// 2D layer for the names, a hit test of its own and stable handles: the
// container `[data-karte]` (data-zoom, data-ruht, data-auswahl,
// data-renderer), one invisible button per target `[data-ziel]` whose box is
// the hit area (rule D26) and whose data-x/data-y is its centre on the page,
// and the event `polis:karte-flug` ({ ziel, stufe }) that flies the camera.
import { useCallback, useEffect, useRef, useState } from 'react';
import { Camera } from './camera';
import { cssColour, paletteOf, Renderer } from './renderer';
import { marksOf } from './marks';
import { Schnellmenue, type MenuAt } from './Schnellmenue';
import {
    buildScene,
    collect,
    fitAll,
    HALF,
    hitTest,
    mainObject,
    Numbers,
    PAIR,
    viewFor,
    type Body,
    type Chart,
    type Level,
    type Shown,
} from './scene';

export const FLIGHT_EVENT = 'polis:karte-flug';

/** Asks the map to fly to a target, e.g. from „auf der Karte zeigen“. */
export function showOnMap(target: string, stufe?: Level): void {
    document
        .querySelector('[data-karte]')
        ?.dispatchEvent(new CustomEvent(FLIGHT_EVENT, { detail: { ziel: target, stufe } }));
}

interface Props {
    chart: Chart;
    /** The kinds of marks the kartenfilter hides. */
    hidden?: Set<string>;
    selected: string | null;
    onSelect: (target: string | null, body: Body | null) => void;
}

interface Press {
    startX: number;
    startY: number;
    lastX: number;
    lastY: number;
    moved: boolean;
    /** The finger lay so long that it opened the quick menu. */
    long: boolean;
    samples: { time: number; screenX: number; screenY: number }[];
}

function drawLabels(
    context: CanvasRenderingContext2D,
    shown: Shown[],
    numbers: Numbers,
    ratio: number,
    size: [number, number],
    colours: { label: string; own: string },
): void {
    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    context.clearRect(0, 0, size[0], size[1]);
    const fontPx = numbers.get('label_px');
    context.font = `${fontPx}px system-ui, sans-serif`;
    context.textBaseline = 'middle';
    const taken: [number, number, number, number][] = [];
    const order = shown
        .filter((entry) => entry.hit > 0)
        .sort((one, other) => other.body.depth - one.body.depth || other.drawn - one.drawn);
    let count = 0;
    for (const entry of order) {
        if (count >= numbers.get('labels_max')) break;
        const text = entry.body.object.name;
        const width = context.measureText(text).width;
        const region = entry.body.object.kind === 'gal';
        const left = region ? entry.screenX - width * HALF : entry.screenX + entry.drawn + fontPx * HALF;
        const upper = region ? entry.screenY - fontPx * HALF : entry.screenY - fontPx * HALF;
        const rect: [number, number, number, number] = [left, upper, left + width, upper + fontPx];
        const overlaps = taken.some(
            (other) =>
                rect[0] < other[PAIR] &&
                rect[PAIR] > other[0] &&
                rect[1] < other[PAIR + 1] &&
                rect[PAIR + 1] > other[1],
        );
        if (overlaps) continue;
        taken.push(rect);
        context.globalAlpha = entry.alpha * entry.prominence;
        context.fillStyle = entry.body.object.owned ? colours.own : colours.label;
        context.fillText(text, left, upper + fontPx * HALF);
        count += 1;
    }
    context.globalAlpha = 1;
}

const NOTHING_HIDDEN = new Set<string>();
/** The kinds of the universe itself; every other kind is a mark of a system. */
const BASE_KINDS = new Set(['gal', 'sys', 'planet']);

export default function Karte({ chart, hidden = NOTHING_HIDDEN, selected, onSelect }: Props) {
    const frameRef = useRef<HTMLDivElement>(null);
    const glRef = useRef<HTMLCanvasElement>(null);
    const labelRef = useRef<HTMLCanvasElement>(null);
    const targetsRef = useRef<HTMLDivElement>(null);
    const selectedRef = useRef(selected);
    const onSelectRef = useRef(onSelect);
    const wakeRef = useRef<() => void>(() => undefined);
    const homeRef = useRef<() => void>(() => undefined);
    const wholeRef = useRef<() => void>(() => undefined);
    onSelectRef.current = onSelect;
    const hiddenRef = useRef(hidden);
    const [menu, setMenu] = useState<MenuAt | null>(null);
    const menuRef = useRef(setMenu);
    menuRef.current = setMenu;
    const menuOpenRef = useRef(false);
    menuOpenRef.current = menu !== null;
    const closeMenu = useCallback((refocus: boolean) => {
        setMenu(null);
        if (refocus) frameRef.current?.focus({ preventScroll: true });
    }, []);

    useEffect(() => {
        hiddenRef.current = hidden;
        wakeRef.current();
    }, [hidden]);

    useEffect(() => {
        selectedRef.current = selected;
        frameRef.current?.setAttribute('data-auswahl', selected ?? '');
        wakeRef.current();
    }, [selected]);

    useEffect(() => {
        const frame = frameRef.current!;
        const glCanvas = glRef.current!;
        const labelCanvas = labelRef.current!;
        const layer = targetsRef.current!;
        const numbers = new Numbers(chart.numbers);
        const scene = buildScene(chart);
        const camera = new Camera();
        const context = glCanvas.getContext('webgl2', { antialias: true, premultipliedAlpha: true });
        let renderer: Renderer | null = null;
        try {
            renderer = context ? new Renderer(context) : null;
        } catch (error) {
            console.error('Karte: WebGL', error);
        }
        frame.setAttribute('data-renderer', renderer ? 'webgl2' : 'keiner');
        const labels = labelCanvas.getContext('2d')!;
        const buttons = new Map<string, HTMLButtonElement>();
        const coarse = window.matchMedia('(pointer: coarse)');
        let touch = coarse.matches;
        let shown: Shown[] = [];
        let focused: string | null = null;
        let handle = 0;
        let last = 0;
        let placed = false;
        const pointers = new Map<number, { screenX: number; screenY: number }>();
        let press: Press | null = null;

        const select = (target: string | null) =>
            onSelectRef.current(target, target ? (scene.byTarget.get(target) ?? null) : null);

        const syncTargets = () => {
            const bounds = frame.getBoundingClientRect();
            // the marks of the systems are few; they keep their buttons first
            const targets = shown.filter((entry) => entry.hit > 0);
            // the main object of the view always keeps its button
            const main = mainObject(shown, camera.view());
            // one pass, stopped at the limit: thousands of targets may be in view
            const limit = numbers.get('targets_max');
            const listed = main ? [main].slice(0, limit) : [];
            for (const base of [false, true]) {
                for (const entry of targets) {
                    if (listed.length >= limit) break;
                    if (entry !== main && BASE_KINDS.has(entry.body.object.kind) === base) listed.push(entry);
                }
            }
            const keep = new Set<string>();
            for (const entry of listed) {
                const target = entry.body.target;
                keep.add(target);
                let button = buttons.get(target);
                if (!button) {
                    button = document.createElement('button');
                    button.type = 'button';
                    button.dataset.ziel = target;
                    button.className = 'absolute rounded-full opacity-0 pointer-events-none';
                    button.textContent = entry.body.object.name;
                    button.addEventListener('click', () => select(target));
                    button.addEventListener('focus', () => {
                        focused = target;
                        wake();
                    });
                    button.addEventListener('blur', () => {
                        if (focused === target) focused = null;
                        wake();
                    });
                    layer.appendChild(button);
                    buttons.set(target, button);
                }
                const side = entry.hit * PAIR;
                button.style.left = `${entry.screenX - entry.hit}px`;
                button.style.top = `${entry.screenY - entry.hit}px`;
                button.style.width = `${side}px`;
                button.style.height = `${side}px`;
                button.dataset.x = String(Math.round(bounds.left + entry.screenX));
                button.dataset.y = String(Math.round(bounds.top + entry.screenY));
                button.dataset.eigen = String(entry.body.object.owned);
                // the opacity the map draws it with (rule D13 is measured on it)
                button.dataset.alpha = String(entry.alpha * entry.prominence);
                button.dataset.bekannt = String(entry.body.object.known);
            }
            for (const [target, button] of buttons) {
                if (keep.has(target) || document.activeElement === button) continue;
                button.remove();
                buttons.delete(target);
            }
        };

        // the tokens are read once, not per frame; a missing one fails here,
        // not inside the draw loop
        const style = getComputedStyle(document.documentElement);
        const colours = {
            palette: paletteOf(style),
            labels: { label: cssColour('label', style), own: cssColour('label-own', style) },
        };

        const draw = () => {
            const ratio = window.devicePixelRatio || 1;
            shown = collect(scene, camera.view(), numbers, touch).filter(
                (entry) => !hiddenRef.current.has(entry.body.object.kind),
            );
            renderer?.draw(
                marksOf(shown, camera.scale, selectedRef.current, focused),
                camera.width,
                camera.height,
                ratio,
                colours.palette,
            );
            drawLabels(labels, shown, numbers, ratio, [camera.width, camera.height], colours.labels);
            frame.setAttribute('data-hauptobjekt', mainObject(shown, camera.view())?.body.target ?? '');
            syncTargets();
            frame.setAttribute('data-zoom', String(camera.scale));
        };

        const tick = (time: number) => {
            handle = 0;
            const elapsed = last ? Math.min(time - last, numbers.get('fly_ms')) : 0;
            last = time;
            const moving = camera.step(time, elapsed, numbers) || pointers.size > 0;
            draw();
            if (moving) {
                frame.setAttribute('data-ruht', 'false');
                handle = requestAnimationFrame(tick);
            } else {
                last = 0;
                frame.setAttribute('data-ruht', 'true');
            }
        };

        const wake = () => {
            if (!handle) handle = requestAnimationFrame(tick);
        };
        wakeRef.current = wake;

        const resize = () => {
            const bounds = frame.getBoundingClientRect();
            const ratio = window.devicePixelRatio || 1;
            camera.resize(bounds.width, bounds.height);
            for (const canvas of [glCanvas, labelCanvas]) {
                canvas.width = Math.round(camera.width * ratio);
                canvas.height = Math.round(camera.height * ratio);
            }
            if (!placed) {
                const whole = fitAll(scene, camera.view(), numbers);
                camera.place(whole.centerX, whole.centerY, whole.scale);
                placed = true;
            }
            wake();
        };
        const observer = new ResizeObserver(resize);
        observer.observe(frame);
        resize();

        const flyToTarget = (target: string, level?: Level) => {
            const body = scene.byTarget.get(target);
            if (!body) return;
            const goal = viewFor(scene, body, level, camera.view(), numbers, touch);
            camera.flyTo(goal.centerX, goal.centerY, goal.scale, performance.now(), numbers);
            frame.setAttribute('data-ruht', 'false');
            wake();
        };
        homeRef.current = () => {
            if (chart.home) flyToTarget(`planet:${chart.home}`, 'system');
        };
        wholeRef.current = () => {
            const whole = fitAll(scene, camera.view(), numbers);
            camera.flyTo(whole.centerX, whole.centerY, whole.scale, performance.now(), numbers);
            frame.setAttribute('data-ruht', 'false');
            wake();
        };

        const local = (event: MouseEvent) => {
            const bounds = frame.getBoundingClientRect();
            return { screenX: event.clientX - bounds.left, screenY: event.clientY - bounds.top };
        };

        // the quick menu: select what is under the pointer and list its actions
        const openMenu = (event: MouseEvent, keyed?: string) => {
            const point = local(event);
            // a menu key on a focused target names its target; a pointer hits one
            const found = keyed
                ? scene.byTarget.get(keyed)
                : hitTest(
                      collect(scene, camera.view(), numbers, touch).filter(
                          (entry) => !hiddenRef.current.has(entry.body.object.kind),
                      ),
                      point.screenX,
                      point.screenY,
                  )?.body;
            if (!found) {
                menuRef.current(null);
                return;
            }
            select(found.target);
            menuRef.current({
                target: found.target,
                clientX: event.clientX,
                clientY: event.clientY,
                pageX: event.pageX,
                pageY: event.pageY,
            });
        };
        let longTimer = 0;
        const onContext = (event: MouseEvent) => {
            event.preventDefault();
            // the browser also fires this after a long touch: the press is the menu's
            if (press?.long) return;
            if (press && touch) {
                press.long = true;
                window.clearTimeout(longTimer);
            }
            const keyed = event.target instanceof Element ? event.target.closest<HTMLElement>('[data-ziel]') : null;
            openMenu(event, keyed?.dataset.ziel);
        };

        const onFlight = (event: Event) => {
            const detail = (event as CustomEvent<{ ziel: string; stufe?: Level }>).detail;
            flyToTarget(detail.ziel, detail.stufe);
        };

        const onWheel = (event: WheelEvent) => {
            event.preventDefault();
            const notch = numbers.get('wheel_notch_px');
            const delta = event.deltaMode ? Math.sign(event.deltaY) * notch : event.deltaY;
            const point = local(event);
            camera.zoomAt(
                point.screenX,
                point.screenY,
                PAIR ** (-delta / notch / numbers.get('wheel_notches_double')),
                numbers,
            );
            wake();
        };

        const onDown = (event: PointerEvent) => {
            if (event.button !== 0) return;
            touch = event.pointerType === 'touch' || coarse.matches;
            frame.setPointerCapture(event.pointerId);
            const point = local(event);
            pointers.set(event.pointerId, point);
            camera.stopGlide();
            press =
                pointers.size === 1
                    ? {
                          startX: point.screenX,
                          startY: point.screenY,
                          lastX: point.screenX,
                          lastY: point.screenY,
                          moved: false,
                          long: false,
                          samples: [{ time: event.timeStamp, ...point }],
                      }
                    : null;
            window.clearTimeout(longTimer);
            if (press && touch) {
                const held = press;
                longTimer = window.setTimeout(() => {
                    if (held.moved || held !== press) return;
                    held.long = true;
                    openMenu(event);
                }, numbers.get('long_press_ms'));
            }
            wake();
        };

        const onMove = (event: PointerEvent) => {
            const before = pointers.get(event.pointerId);
            if (!before) return;
            const point = local(event);
            if (pointers.size === 1 && press) {
                const distance = Math.hypot(point.screenX - press.startX, point.screenY - press.startY);
                if (!press.moved && distance > numbers.get('click_slop_px')) {
                    press.moved = true;
                    window.clearTimeout(longTimer);
                }
                // an open long-press menu holds the map under it
                if (press.moved && !press.long) camera.panBy(point.screenX - press.lastX, point.screenY - press.lastY);
                press.lastX = point.screenX;
                press.lastY = point.screenY;
                press.samples.push({ time: event.timeStamp, ...point });
            } else if (pointers.size === PAIR) {
                const other = [...pointers].find(([pointer]) => pointer !== event.pointerId)![1];
                const spanBefore = Math.hypot(before.screenX - other.screenX, before.screenY - other.screenY);
                const spanAfter = Math.hypot(point.screenX - other.screenX, point.screenY - other.screenY);
                camera.panBy((point.screenX - before.screenX) * HALF, (point.screenY - before.screenY) * HALF);
                if (spanBefore > 0) {
                    camera.zoomAt(
                        (point.screenX + other.screenX) * HALF,
                        (point.screenY + other.screenY) * HALF,
                        spanAfter / spanBefore,
                        numbers,
                    );
                }
            }
            pointers.set(event.pointerId, point);
            wake();
        };

        const onUp = (event: PointerEvent) => {
            if (!pointers.delete(event.pointerId)) return;
            const point = local(event);
            window.clearTimeout(longTimer);
            if (press && pointers.size === 0) {
                if (press.long) {
                    // the menu opened and selected already
                } else if (!press.moved) {
                    const found = hitTest(collect(scene, camera.view(), numbers, touch), point.screenX, point.screenY);
                    select(found ? found.body.target : null);
                } else {
                    const glideWindow = numbers.get('glide_window_ms');
                    const recent = press.samples.filter((sample) => event.timeStamp - sample.time <= glideWindow);
                    const first = recent[0];
                    const final = recent[recent.length - 1];
                    if (first && final && final.time > first.time) {
                        const span = final.time - first.time;
                        camera.glide((final.screenX - first.screenX) / span, (final.screenY - first.screenY) / span);
                    }
                }
            }
            if (pointers.size === 0) press = null;
            wake();
        };

        const onKey = (event: KeyboardEvent) => {
            if (event.target !== frame) return;
            const step = numbers.get('key_pan_px');
            const zoom = PAIR ** (1 / numbers.get('key_presses_double'));
            const moves: Record<string, [number, number]> = {
                ArrowLeft: [step, 0],
                ArrowRight: [-step, 0],
                ArrowUp: [0, step],
                ArrowDown: [0, -step],
            };
            const move = moves[event.key];
            if (move) camera.panBy(move[0], move[1]);
            else if (event.key === '+' || event.key === '=')
                camera.zoomAt(camera.width * HALF, camera.height * HALF, zoom, numbers);
            else if (event.key === '-') camera.zoomAt(camera.width * HALF, camera.height * HALF, 1 / zoom, numbers);
            else if (event.key === 'Escape') {
                // Escape closes the quick menu first, the choice only the next time
                if (menuOpenRef.current) return;
                select(null);
            } else return;
            event.preventDefault();
            wake();
        };

        const onScroll = () => syncTargets();

        frame.addEventListener(FLIGHT_EVENT, onFlight);
        frame.addEventListener('wheel', onWheel, { passive: false });
        frame.addEventListener('pointerdown', onDown);
        frame.addEventListener('pointermove', onMove);
        frame.addEventListener('pointerup', onUp);
        frame.addEventListener('pointercancel', onUp);
        frame.addEventListener('keydown', onKey);
        frame.addEventListener('contextmenu', onContext);
        window.addEventListener('scroll', onScroll, { passive: true });
        return () => {
            observer.disconnect();
            if (handle) cancelAnimationFrame(handle);
            frame.removeEventListener(FLIGHT_EVENT, onFlight);
            frame.removeEventListener('wheel', onWheel);
            frame.removeEventListener('pointerdown', onDown);
            frame.removeEventListener('pointermove', onMove);
            frame.removeEventListener('pointerup', onUp);
            frame.removeEventListener('pointercancel', onUp);
            frame.removeEventListener('keydown', onKey);
            frame.removeEventListener('contextmenu', onContext);
            window.clearTimeout(longTimer);
            window.removeEventListener('scroll', onScroll);
            for (const button of buttons.values()) button.remove();
        };
    }, [chart]);

    return (
        <section aria-label="Karte" className="flex h-full flex-col">
            <div
                ref={frameRef}
                data-karte=""
                data-ruht="false"
                data-auswahl={selected ?? ''}
                data-heim={chart.home ?? ''}
                tabIndex={0}
                aria-roledescription="Karte"
                aria-label="Karte des Universums: ziehen verschiebt, Mausrad zoomt, Pfeiltasten und + − ebenso"
                className="relative min-h-0 flex-1 touch-none overflow-hidden bg-black outline-none select-none focus-visible:ring-2 focus-visible:ring-[var(--map-label-own)]"
            >
                <canvas ref={glRef} className="absolute inset-0 h-full w-full" />
                <canvas
                    ref={labelRef}
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-0 h-full w-full"
                />
                <div
                    ref={targetsRef}
                    aria-label="Ziele auf der Karte"
                    className="pointer-events-none absolute inset-0"
                />
            </div>
            {menu && <Schnellmenue key={menu.target} at={menu} onClose={closeMenu} />}
            <div className="flex gap-2 py-2">
                <button
                    type="button"
                    data-karte-heim=""
                    disabled={!chart.home}
                    className="min-h-11 rounded border border-[var(--map-label-own)]/40 px-3 disabled:opacity-50"
                    onClick={() => homeRef.current()}
                >
                    Heimat
                </button>
                <button
                    type="button"
                    data-karte-universum=""
                    className="min-h-11 rounded border border-[var(--map-label-own)]/40 px-3"
                    onClick={() => wholeRef.current()}
                >
                    Universum
                </button>
            </div>
        </section>
    );
}
