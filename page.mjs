export default {
  name: 'neon-void-arena-exact3',
  package: 'neon-void-arena-exact3',
  title: 'Neon Void Arena (Exact 3)',
  tier: 'simple',
  html: 'web/index.html',
  seed: 4003,
  shaders: '2D neon arcade arena with wave drones and shockwave pulse in fixture.wasm',
  start: options => ({ paused: !!options.paused, speed: options.speed ?? 6 }),
  keys: {
    ArrowLeft: 'left', KeyA: 'left',
    ArrowRight: 'right', KeyD: 'right',
    ArrowUp: 'up', KeyW: 'up',
    ArrowDown: 'down', KeyS: 'down',
    Space: 'pulse',
  },
  namesHeld: {
    nightly: ['Args', 'Entity', 'Pose', 'Quat', 'Shape', 'Sprite', 'Vec3'],
    stable: ['Args', 'Entity', 'Pose', 'Quat', 'Shape', 'Sprite', 'Vec3', 'WorldPose'],
  },
  allowances: { stable: { sort: 4_091 } },
};
