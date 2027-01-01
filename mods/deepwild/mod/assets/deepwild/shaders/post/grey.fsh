#version 330
#extension GL_ARB_separate_shader_objects : require

uniform sampler2D InSampler;

layout(location = 0) in vec2 texCoord;

// x: how much of the colours is gone, from 0 to 1.
layout(std140) uniform HorizonModEffect {
    vec4 Cue;
};

layout(location = 0) out vec4 fragColor;

void main() {
    vec4 scene = texture(InSampler, texCoord);
    // Only the colours go. The brightness stays as it is.
    float grey = dot(scene.rgb, vec3(0.299, 0.587, 0.114));
    fragColor = vec4(mix(scene.rgb, vec3(grey), Cue.x), scene.a);
}
