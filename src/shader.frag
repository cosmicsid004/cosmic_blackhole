// https://youtu.be/nkHx41zTqYE?si=dhF5BH6X5j5GRvO7

#version 100
precision highp float;
varying vec2 uv; // pixel pos on screen

// instructons from RUST to GPU
uniform vec3 camPos, camRight, camUp, camFwd;
uniform float aspect, time, lensing, diskOn;

// assestion disk: gases around the blackhole
const float DISK_IN = 3.0;
const float DISK_OUT = 12.0;

// random number machine
float hash(vec3 p) {
    p = fract(p * 0.3183099 + vec3(0.1, 0.2, 0.3));
    p *= 17.0;
    return fract(p.x * p.y * p.z *(p.x + p.y + p.z));
}

float noise(vec3 x) {
    vec3 i = floor(x), f = fract(x);

    // makes the randomness smooth
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x),
                mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
            mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x),
                mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}


vec3 sky(vec3 d) {
    vec3 p = d * 90.0;
    vec3 cell = floor(p);
    float h = hash(cell);
    float star = step(0.975, h) * smoothstep(0.35, 0.0, length(fract(p) - 0.5));
    vec3 tint = mix(vec3(0.7, 0.8, 1.0), vec3(1.0, 0.85, 0.65), hash(cell + 7.0));
    float band = exp(-12.0 * pow(dot(d, normalize(vec3(0.3, 1.0, 0.2))), 2.0));
    vec3 neb = vec3(0.05, 0.045, 0.09) * band * (0.3 + noise(d * 6.0) + 0.5 * noise(d * 17.0));
    return tint * star * 1.4 + neb;
}


vec4 disk(vec3 hit, vec3 rayDir) {
    float r = length(hit.xz);
    float t = (r - DISK_IN) / (DISK_OUT - DISK_IN);

    // rotating streaks 
    float a = atan(hit.z, hit.x) - time * 6.0 * pow(r, -1.5);
    vec3 q = vec3(cos(a) * 2.0, sin(a) * 2.0, r * 2.2);
    float streak = 0.55 * noise(q) + 0.3 * noise(q * 2.3) + 0.15 * noise(q * 5.1);

    // Dopplet + redshift
    float v = sqrt(0.5 / (r - 1.0));
    vec3 orbit = normalize(vec3(-hit.z, 0.0, hit.x));
    float g = sqrt(1.0 - 1.0 / r) * sqrt(1.0 - v * v) / (1.0 - v * dot(orbit, -rayDir));

    vec3 col = mix(vec3(1.0, 0.92, 0.75), vec3(1.0, 0.45, 0.08), smoothstep(0.0, 0.35, t));
    col = mix(col, vec3(0.45, 0.07, 0.01), smoothstep(0.35, 1.0, t));

    float edge = smoothstep(0.0, 0.06, t) * smoothstep(1.0, 0.6, t);
    float bright = edge * (0.35 + 1.3 * streak * streak) * pow(g, 3.0) * 2.4 * (1.0 - 0.6 * t);
    return vec4(col * bright, clamp(edge * (0.5 + streak), 0.0, 0.95)); //rgb + opacity
}


void main() {
    // ray direction for a pixel
    vec2 p = (uv * 2.0 - 1.0) * vec2(aspect, 1.0);
    vec3 dir = normalize(camFwd + 0.6 * (p.x * camRight + p.y * camUp));

    vec3 pos = camPos;
    vec3 vel = dir;
    vec3 L = cross(pos, vel);
    float h2 = dot(L, L);

    vec3 color = vec3(0.0);
    float transmit = 1.0;
    bool captured = false;

    for (int i = 0; i < 400; i++) {
        float r = length(pos);
        if (r < 1.0) { captured = true; break; }
        if (r > 40.0 && dot(pos, vel) > 0.0) break;

        float dt = clamp(0.08 * r, 0.03, 1.5); // smaller steps near the blackhole

        // gravtional acceleration 
        #define ACC(x) (-1.5 * h2 * lensing * (x) / pow(dot(x, x), 2.5))
        vec3 k1x = vel, k1v = ACC(pos);
        vec3 k2x = vel + 0.5 * dt * k1v, k2v = ACC(pos + 0.5 * dt * k1x);
        vec3 k3x = vel + 0.5 * dt * k2v, k3v = ACC(pos + 0.5 * dt * k2x);
        vec3 k4x = vel + dt * k3v, k4v = ACC(pos + dt * k3x);
        vec3 next = pos + dt / 6.0 * (k1x + 2.0 * k2x + 2.0 * k3x + k4x);
        vel += dt / 6.0 * (k1v + 2.0 * k2v + 2.0 * k3v + k4v);

        // disk crossing
        if (diskOn > 0.5 && pos.y * next.y < 0.0) {
            vec3 hit = mix(pos, next, pos.y / (pos.y - next.y));
            float hr = length(hit.xz);
            if (hr > DISK_IN && hr < DISK_OUT) {
                vec4 d = disk(hit, normalize(vel));
                color += transmit * d.a * d.rgb;
                transmit *= 1.0 - d.a;
            }
        }

        pos = next;
    }

    if (!captured) color += transmit * sky(normalize(vel));

    color = vec3(1.0) - exp(-color * 1.3); // tone mapping
    gl_FragColor = vec4(pow(color, vec3(0.9)), 1.0);
}