// The camera of the map: a hand camera (drag, glide), a seamless zoom that
// eases toward its goal and keeps the point under the pointer in place, and
// flights along the smooth path of van Wijk and Nuij (2003), which zooms out
// on the way when the goal is far (okf/architecture/map.md).
import { clamp, HALF, Numbers, scaleLimits, PAIR, type View } from './scene';

interface Anchor {
    screenX: number;
    screenY: number;
    worldX: number;
    worldY: number;
}

interface Flight {
    start: number;
    duration: number;
    path: (progress: number) => [number, number, number];
}

/** The path of van Wijk and Nuij between two views given as centre and
 * width in map units; the curvature ρ = √2 is the one of the paper. */
export function smoothPath(
    from: [number, number, number],
    goal: [number, number, number],
): (progress: number) => [number, number, number] {
    const curve = Math.SQRT2;
    const curveSquared = curve * curve;
    const curveFourth = curveSquared * curveSquared;
    const [fromX, fromY, fromWidth] = from;
    const [goalX, goalY, goalWidth] = goal;
    const deltaX = goalX - fromX;
    const deltaY = goalY - fromY;
    const squared = deltaX * deltaX + deltaY * deltaY;
    if (squared < Number.EPSILON) {
        const span = Math.log(goalWidth / fromWidth);
        return (progress) => [
            fromX + progress * deltaX,
            fromY + progress * deltaY,
            fromWidth * Math.exp(span * progress),
        ];
    }
    const distance = Math.sqrt(squared);
    const widths = goalWidth * goalWidth - fromWidth * fromWidth;
    const startTerm = (widths + curveFourth * squared) / (PAIR * fromWidth * curveSquared * distance);
    const endTerm = (widths - curveFourth * squared) / (PAIR * goalWidth * curveSquared * distance);
    const startAngle = Math.log(Math.sqrt(startTerm * startTerm + 1) - startTerm);
    const endAngle = Math.log(Math.sqrt(endTerm * endTerm + 1) - endTerm);
    const length = (endAngle - startAngle) / curve;
    return (progress) => {
        const along = progress * length;
        const coshStart = Math.cosh(startAngle);
        const travelled =
            (fromWidth / (curveSquared * distance)) *
            (coshStart * Math.tanh(curve * along + startAngle) - Math.sinh(startAngle));
        return [
            fromX + travelled * deltaX,
            fromY + travelled * deltaY,
            (fromWidth * coshStart) / Math.cosh(curve * along + startAngle),
        ];
    };
}

export class Camera {
    centerX = 0;
    centerY = 0;
    scale = 1;
    width = 1;
    height = 1;
    private goalScale = 1;
    private anchor: Anchor | null = null;
    private flight: Flight | null = null;
    private glideX = 0;
    private glideY = 0;

    view(): View {
        return {
            centerX: this.centerX,
            centerY: this.centerY,
            scale: this.scale,
            width: this.width,
            height: this.height,
        };
    }

    resize(width: number, height: number): void {
        this.width = Math.max(width, 1);
        this.height = Math.max(height, 1);
    }

    /** Jumps without animation. */
    place(centerX: number, centerY: number, scale: number): void {
        this.centerX = centerX;
        this.centerY = centerY;
        this.scale = scale;
        this.goalScale = scale;
        this.anchor = null;
        this.flight = null;
        this.stopGlide();
    }

    toWorld(screenX: number, screenY: number): [number, number] {
        return [
            this.centerX + (screenX - this.width * HALF) / this.scale,
            this.centerY + (screenY - this.height * HALF) / this.scale,
        ];
    }

    /** Zooms by `factor` around a point of the screen, eased. */
    zoomAt(screenX: number, screenY: number, factor: number, numbers: Numbers): void {
        this.flight = null;
        const [worldX, worldY] = this.toWorld(screenX, screenY);
        this.anchor = { screenX, screenY, worldX, worldY };
        this.goalScale = clamp(this.goalScale * factor, scaleLimits(numbers));
    }

    /** Moves the map with the hand: the point under the pointer follows it. */
    panBy(deltaX: number, deltaY: number): void {
        this.flight = null;
        this.centerX -= deltaX / this.scale;
        this.centerY -= deltaY / this.scale;
        if (this.anchor) {
            this.anchor.screenX += deltaX;
            this.anchor.screenY += deltaY;
        }
    }

    glide(velocityX: number, velocityY: number): void {
        this.glideX = velocityX;
        this.glideY = velocityY;
    }

    stopGlide(): void {
        this.glideX = 0;
        this.glideY = 0;
    }

    flyTo(goalX: number, goalY: number, goalScale: number, now: number, numbers: Numbers): void {
        this.anchor = null;
        this.stopGlide();
        const path = smoothPath(
            [this.centerX, this.centerY, this.width / this.scale],
            [goalX, goalY, this.width / goalScale],
        );
        this.flight = { start: now, duration: numbers.get('fly_ms'), path };
        this.goalScale = goalScale;
    }

    get flying(): boolean {
        return this.flight !== null;
    }

    /** Advances by `elapsed` ms; true while the camera still moves. */
    step(now: number, elapsed: number, numbers: Numbers): boolean {
        const rest = 1 / numbers.get('rest_steps_per_px');
        if (this.flight) {
            const progress = Math.min((now - this.flight.start) / Math.max(this.flight.duration, 1), 1);
            const eased = (1 - Math.cos(Math.PI * progress)) * HALF;
            const [centerX, centerY, width] = this.flight.path(eased);
            this.centerX = centerX;
            this.centerY = centerY;
            this.scale = this.width / width;
            if (progress >= 1) {
                this.scale = this.goalScale;
                this.flight = null;
            }
            return true;
        }
        let moving = false;
        if (this.goalScale !== this.scale) {
            const share = 1 - Math.exp(-elapsed / numbers.get('ease_ms'));
            const logScale = Math.log(this.scale) + (Math.log(this.goalScale) - Math.log(this.scale)) * share;
            this.scale = Math.exp(logScale);
            const remaining = Math.abs(this.goalScale / this.scale - 1) * Math.max(this.width, this.height);
            if (remaining < rest) this.scale = this.goalScale;
            if (this.anchor) {
                this.centerX = this.anchor.worldX - (this.anchor.screenX - this.width * HALF) / this.scale;
                this.centerY = this.anchor.worldY - (this.anchor.screenY - this.height * HALF) / this.scale;
            }
            moving = true;
        } else {
            this.anchor = null;
        }
        if (this.glideX !== 0 || this.glideY !== 0) {
            this.panBy(this.glideX * elapsed, this.glideY * elapsed);
            const keep = Math.exp(-elapsed / numbers.get('inertia_ms'));
            this.glideX *= keep;
            this.glideY *= keep;
            if (Math.hypot(this.glideX, this.glideY) * elapsed < rest) this.stopGlide();
            moving = true;
        }
        return moving;
    }
}
