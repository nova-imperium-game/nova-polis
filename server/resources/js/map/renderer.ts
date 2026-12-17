// The WebGL2 renderer of the map: one instanced quad per mark (a glow, a
// star, a body, a ring), placed in screen pixels that the scene computes in
// double precision, so the zoom from the universe to a world keeps its
// precision. The colours are the tokens `--map-*` of the CSS (L-25); the glow
// and the light live in the shaders.

/** The kinds of marks, by their index in the shader. */
export const SHAPES = ['glow', 'star', 'body', 'ring'] as const;
/** The tones of the palette, by their index in the shader. */
export const TONES = ['galaxy', 'star', 'planet', 'own', 'orbit', 'selected', 'focus', 'fog', 'mark'] as const;

export type Shape = (typeof SHAPES)[number];
export type Tone = (typeof TONES)[number];

export interface Mark {
    screenX: number;
    screenY: number;
    radius: number;
    alpha: number;
    shape: Shape;
    tone: Tone;
    /** The layer of the detail table the mark belongs to (L-24); the tests of rule D13 sweep it per layer. */
    layer: 'galaxy' | 'orbit' | 'star' | 'planet' | 'mark' | 'select';
}

// The attributes of one instance and the fields each one takes.
const LAYOUT: [string, ...string[]][] = [
    ['a_center', 'screenX', 'screenY'],
    ['a_radius', 'radius'],
    ['a_alpha', 'alpha'],
    ['a_shape', 'shape'],
    ['a_tone', 'tone'],
];
const STRIDE = LAYOUT.reduce((sum, entry) => sum + entry.length - 1, 0);
const CORNERS = [
    [-1, -1],
    [1, -1],
    [-1, 1],
    [1, 1],
];

const VERTEX = `#version 300 es
in vec2 a_corner;
in vec2 a_center;
in float a_radius;
in float a_alpha;
in float a_shape;
in float a_tone;
uniform vec2 u_size;
out vec2 v_local;
out float v_radius;
flat out float v_alpha;
flat out int v_shape;
flat out int v_tone;
void main() {
    // a star carries its halo: its quad is four times its body
    float reach = (a_shape == 1.0 ? 4.0 : 1.0) * a_radius + 1.5;
    vec2 pixel = a_center + a_corner * reach;
    v_local = a_corner * reach;
    v_radius = a_radius;
    v_alpha = a_alpha;
    v_shape = int(a_shape);
    v_tone = int(a_tone);
    gl_Position = vec4(pixel / u_size * 2.0 - 1.0, 0.0, 1.0) * vec4(1.0, -1.0, 1.0, 1.0);
}`;

const FRAGMENT = `#version 300 es
precision highp float;
in vec2 v_local;
in float v_radius;
flat in float v_alpha;
flat in int v_shape;
flat in int v_tone;
out vec4 colour;
uniform vec3 u_palette[9];
void main() {
    vec3 tint = u_palette[v_tone];
    float dist = length(v_local);
    float edge = 1.0;
    float cover = 0.0;
    if (v_shape == 0) {
        // glow: a soft disc that thins out to its rim
        float fall = clamp(1.0 - dist / v_radius, 0.0, 1.0);
        cover = 0.35 * fall * fall;
    } else if (v_shape == 1) {
        float core = 1.0 - smoothstep(v_radius - edge, v_radius + edge, dist);
        float halo = clamp(1.0 - dist / (4.0 * v_radius), 0.0, 1.0);
        cover = max(core, 0.45 * halo * halo * halo);
        tint = mix(tint, vec3(1.0), core * 0.4);
    } else if (v_shape == 2) {
        cover = 1.0 - smoothstep(v_radius - edge, v_radius + edge, dist);
        // light from the upper left
        vec2 normal = v_local / max(v_radius, 1.0);
        float light = clamp(0.55 - 0.45 * dot(normal, vec2(0.7, 0.7)), 0.2, 1.0);
        tint *= light + 0.25;
    } else {
        cover = 1.0 - smoothstep(0.0, 1.2, abs(dist - v_radius));
    }
    float alpha = cover * v_alpha;
    if (alpha <= 0.002) discard;
    colour = vec4(tint * alpha, alpha);
}`;

function compile(context: WebGL2RenderingContext, kind: number, source: string): WebGLShader {
    const shader = context.createShader(kind)!;
    context.shaderSource(shader, source);
    context.compileShader(shader);
    if (!context.getShaderParameter(shader, context.COMPILE_STATUS)) {
        throw new Error(context.getShaderInfoLog(shader) ?? 'Shader');
    }
    return shader;
}

export class Renderer {
    private readonly program: WebGLProgram;
    private readonly instances: WebGLBuffer;
    private readonly array: WebGLVertexArrayObject;
    private readonly sizeSlot: WebGLUniformLocation | null;
    private readonly paletteSlot: WebGLUniformLocation | null;
    private readonly context: WebGL2RenderingContext;
    private buffer = new Float32Array(STRIDE);

    constructor(context: WebGL2RenderingContext) {
        this.context = context;
        const program = context.createProgram();
        context.attachShader(program, compile(context, context.VERTEX_SHADER, VERTEX));
        context.attachShader(program, compile(context, context.FRAGMENT_SHADER, FRAGMENT));
        context.linkProgram(program);
        if (!context.getProgramParameter(program, context.LINK_STATUS)) {
            throw new Error(context.getProgramInfoLog(program) ?? 'Programm');
        }
        this.program = program;
        this.sizeSlot = context.getUniformLocation(program, 'u_size');
        this.paletteSlot = context.getUniformLocation(program, 'u_palette');
        this.array = context.createVertexArray();
        context.bindVertexArray(this.array);
        const corners = context.createBuffer();
        context.bindBuffer(context.ARRAY_BUFFER, corners);
        context.bufferData(context.ARRAY_BUFFER, new Float32Array(CORNERS.flat()), context.STATIC_DRAW);
        const cornerSlot = context.getAttribLocation(program, 'a_corner');
        context.enableVertexAttribArray(cornerSlot);
        context.vertexAttribPointer(cornerSlot, CORNERS[0]!.length, context.FLOAT, false, 0, 0);
        this.instances = context.createBuffer();
        context.bindBuffer(context.ARRAY_BUFFER, this.instances);
        const bytes = Float32Array.BYTES_PER_ELEMENT;
        let offset = 0;
        for (const [name, ...fields] of LAYOUT) {
            const slot = context.getAttribLocation(program, name);
            context.enableVertexAttribArray(slot);
            context.vertexAttribPointer(slot, fields.length, context.FLOAT, false, STRIDE * bytes, offset * bytes);
            context.vertexAttribDivisor(slot, 1);
            offset += fields.length;
        }
        context.bindVertexArray(null);
    }

    /** Draws the marks on a canvas of `width` × `height` css px. */
    draw(marks: Mark[], width: number, height: number, ratio: number, palette: Float32Array): void {
        const context = this.context;
        if (this.buffer.length < marks.length * STRIDE) {
            this.buffer = new Float32Array(marks.length * STRIDE * (1 + 1));
        }
        marks.forEach((mark, index) => {
            const base = index * STRIDE;
            this.buffer[base] = mark.screenX;
            this.buffer[base + 1] = mark.screenY;
            this.buffer.set(
                [mark.radius, mark.alpha, SHAPES.indexOf(mark.shape), TONES.indexOf(mark.tone)],
                base + LAYOUT[0]!.length - 1,
            );
        });
        context.viewport(0, 0, Math.round(width * ratio), Math.round(height * ratio));
        context.clearColor(0, 0, 0, 0);
        context.clear(context.COLOR_BUFFER_BIT);
        context.enable(context.BLEND);
        context.blendFunc(context.ONE, context.ONE_MINUS_SRC_ALPHA);
        context.useProgram(this.program);
        context.uniform2f(this.sizeSlot, width, height);
        context.uniform3fv(this.paletteSlot, palette);
        context.bindVertexArray(this.array);
        context.bindBuffer(context.ARRAY_BUFFER, this.instances);
        context.bufferData(context.ARRAY_BUFFER, this.buffer.subarray(0, marks.length * STRIDE), context.DYNAMIC_DRAW);
        context.drawArraysInstanced(context.TRIANGLE_STRIP, 0, CORNERS.length, marks.length);
        context.bindVertexArray(null);
    }
}

const HEX_COLOUR = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i;

/** A token of the map as the CSS has it: `--map-<name>` as `#rrggbb` (L-25). */
export function cssColour(name: string, style: CSSStyleDeclaration): string {
    const value = style.getPropertyValue(`--map-${name}`).trim();
    if (!HEX_COLOUR.test(value)) throw new Error(`Farbe --map-${name} fehlt oder ist kein #rrggbb`);
    return value;
}

/** The token as shader floats. */
export function mapColour(name: string, style: CSSStyleDeclaration): [number, number, number] {
    const match = HEX_COLOUR.exec(cssColour(name, style))!;
    const [red, green, blue] = match.slice(1).map((channel) => Number.parseInt(channel, 16) / 255);
    return [red!, green!, blue!];
}

/** The palette for the shader, in the order of `TONES`. */
export function paletteOf(style: CSSStyleDeclaration): Float32Array {
    return new Float32Array(TONES.flatMap((tone) => mapColour(tone, style)));
}
