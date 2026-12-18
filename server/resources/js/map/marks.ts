// The marks of the map by layer (L-24): what the renderer draws for the
// bodies in view, weighted by their prominence (Q-05).
import type { Mark } from './renderer.ts';
import { HALF, PAIR, type Shown } from './scene.ts';

export function marksOf(shown: Shown[], scale: number, selected: string | null, focused: string | null): Mark[] {
    const marks: Mark[] = [];
    for (const entry of shown) {
        const { body, screenX, screenY, drawn, opened } = entry;
        const alpha = entry.alpha * entry.prominence;
        const place = (
            layer: Mark['layer'],
            shape: Mark['shape'],
            tone: Mark['tone'],
            radius: number,
            weight: number,
        ) => marks.push({ screenX, screenY, radius, alpha: weight, shape, tone, layer });
        if (body.object.kind === 'gal') {
            place('galaxy', 'glow', 'galaxy', drawn, alpha * (1 - opened * HALF));
        } else if (body.object.kind === 'sys') {
            if (opened > 0) {
                for (const child of body.children)
                    place('orbit', 'ring', 'orbit', child.object.orbit * scale, entry.alpha * opened);
            }
            place('star', 'star', body.object.known ? 'star' : 'fog', drawn, alpha);
        } else if (body.object.kind === 'planet') {
            place('planet', 'body', !body.object.known ? 'fog' : body.object.owned ? 'own' : 'planet', drawn, alpha);
        } else {
            // an area (a pirate area) glows over its whole extent around its
            // place; the target itself may sit off it on its orbit
            if (body.object.extent > body.object.radius) {
                const centreX = screenX - (body.posX - body.object.pos_x) * scale;
                const centreY = screenY - (body.posY - body.object.pos_y) * scale;
                marks.push({
                    screenX: centreX,
                    screenY: centreY,
                    radius: body.object.extent * scale,
                    alpha,
                    shape: 'glow',
                    tone: 'mark',
                    layer: 'mark',
                });
            }
            place('mark', 'body', 'mark', drawn, alpha);
        }
    }
    for (const entry of shown) {
        if (entry.hit <= 0) continue;
        const { screenX, screenY } = entry;
        const ring = entry.hit;
        if (entry.body.target === selected)
            marks.push({ screenX, screenY, radius: ring, alpha: 1, shape: 'ring', tone: 'selected', layer: 'select' });
        if (entry.body.target === focused)
            marks.push({
                screenX,
                screenY,
                radius: ring + PAIR,
                alpha: 1,
                shape: 'ring',
                tone: 'focus',
                layer: 'select',
            });
    }
    return marks;
}
