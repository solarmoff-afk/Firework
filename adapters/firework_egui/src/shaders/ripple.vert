// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

#version 150

in vec2 a_unit;

uniform vec4 u_rect_ndc;
uniform vec2 u_rect_size;

out vec2 v_local_pos;

void main() {
    float x = mix(u_rect_ndc.x, u_rect_ndc.z, a_unit.x);
    float y = mix(u_rect_ndc.y, u_rect_ndc.w, a_unit.y);
    gl_Position = vec4(x, y, 0.0, 1.0);
    v_local_pos = a_unit * u_rect_size;
}

