// Draws a scene given as plain lists of numbers under the names that a shader gives
// them, and times it: node surface.js PICTURE.png [CUBES]
// The sizes of a shader's values are written here by hand. The tool would read them
// from the shader, as naga does.
const { chromium } = require('playwright');
const fs = require('fs');
const http = require('http');
const path = require('path');

const [, , picture, cubes = '1'] = process.argv;
const shader = fs.readFileSync(path.join(__dirname, 'cube.wgsl'), 'utf8');
// For each name: its place, its kind, and how many numbers each member has.
const shape = { eye: { at: 0, kind: 'uniform', members: [[16, 0], [3, 16]], size: 20 }, corners: { at: 1, kind: 'read-only-storage', members: [[3, 0], [3, 4]], size: 8 } };

(async () => {
  const server = http.createServer((_, to) => to.setHeader('content-type', 'text/html').end('<body style="margin:0"><canvas width=960 height=540></canvas>')).listen(0, '127.0.0.1');
  await new Promise((go) => server.on('listening', go));
  const browser = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader', '--use-gl=angle', '--use-angle=swiftshader', '--enable-features=Vulkan', '--use-vulkan=swiftshader'] });
  const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
  page.on('console', (one) => console.log(one.text()));
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  const said = await page.evaluate(async ([shader, shape, cubes]) => {
    const adapter = await navigator.gpu.requestAdapter(), card = await adapter.requestDevice();
    window.kept = [adapter, card];
    card.lost.then(({ message }) => console.log(`lost: ${message}`));
    const troubles = [];
    card.addEventListener('uncapturederror', ({ error }) => troubles.push(error.message));
    const canvas = document.querySelector('canvas'), to = canvas.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat();
    to.configure({ device: card, format });
    const module = card.createShaderModule({ code: shader });
    const before = performance.now();
    const pipeline = await card.createRenderPipelineAsync({
      layout: 'auto', vertex: { module }, fragment: { module, targets: [{ format }] },
      depthStencil: { format: 'depth24plus', depthWriteEnabled: true, depthCompare: 'less' }, multisample: { count: 4 },
    });
    const compiled = performance.now() - before;

    // What the program would give: numbers side by side, with nothing between them.
    const faces = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
    const corners = [];
    for (let cube = 0; cube < cubes; cube++) {
      const side = Math.ceil(Math.sqrt(cubes)), off = [(cube % side) - (side - 1) / 2, 0, Math.floor(cube / side) - (side - 1) / 2].map((one) => one * 1.6);
      for (const face of faces) {
        const u = [face[1], face[2], face[0]], v = [face[2], face[0], face[1]];
        for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]]) corners.push(...face.map((one, at) => (one + a * u[at] + b * v[at]) / 2 + off[at]), ...face);
      }
    }
    const times = (a, b) => Array.from({ length: 16 }, (_, at) => [0, 1, 2, 3].reduce((sum, k) => sum + a[k * 4 + (at % 4)] * b[Math.floor(at / 4) * 4 + k], 0));
    const [s, c, t, d] = [Math.sin(0.7), Math.cos(0.7), Math.sin(0.5), Math.cos(0.5)], far = 2.6 * Math.sqrt(cubes), f = 1.8;
    const turned = times([1, 0, 0, 0, 0, d, t, 0, 0, -t, d, 0, 0, 0, 0, 1], [c, 0, -s, 0, 0, 1, 0, 0, s, 0, c, 0, 0, 0, 0, 1]);
    const moved = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, -far, 1];
    const seen = [(f * 540) / 960, 0, 0, 0, 0, f, 0, 0, 0, 0, -1, -1, 0, 0, -0.1, 0];
    const given = { eye: [...times(seen, times(moved, turned)), 0.45, 0.8, 0.39], corners };

    /** Puts numbers where the shader wants them, which is not side by side: a vec3f takes the room of four. */
    const padded = (numbers, { members, size }) => {
      const each = members.reduce((sum, [many]) => sum + many, 0), rows = numbers.length / each;
      if (!Number.isInteger(rows)) throw new Error('a row is cut short');
      const all = new Float32Array(rows * size);
      for (let row = 0, from = 0; row < rows; row++) for (const [many, at] of members) for (let one = 0; one < many; one++) all[row * size + at + one] = numbers[from++];
      return all;
    };
    const entries = Object.entries(given).map(([name, numbers]) => {
      const all = padded(numbers, shape[name]);
      const buffer = card.createBuffer({ size: all.byteLength, usage: GPUBufferUsage.COPY_DST | (shape[name].kind === 'uniform' ? GPUBufferUsage.UNIFORM : GPUBufferUsage.STORAGE) });
      card.queue.writeBuffer(buffer, 0, all);
      return { binding: shape[name].at, resource: { buffer } };
    });
    const about = { size: [960, 540], sampleCount: 4, usage: GPUTextureUsage.RENDER_ATTACHMENT };
    const depth = card.createTexture({ ...about, format: 'depth24plus' }), smooth = card.createTexture({ ...about, format });
    const draw = async () => {
      const orders = card.createCommandEncoder();
      const pass = orders.beginRenderPass({
        colorAttachments: [{ view: smooth.createView(), resolveTarget: to.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'discard', clearValue: [0.957, 0.961, 0.965, 1] }],
        depthStencilAttachment: { view: depth.createView(), depthLoadOp: 'clear', depthStoreOp: 'discard', depthClearValue: 1 },
      });
      pass.setPipeline(pipeline);
      pass.setBindGroup(0, card.createBindGroup({ layout: pipeline.getBindGroupLayout(0), entries }));
      pass.draw(corners.length / 6);
      pass.end();
      card.queue.submit([orders.finish()]);
      await card.queue.onSubmittedWorkDone();
    };
    const start = performance.now();
    await draw();
    return { compiled, drawn: performance.now() - start, numbers: corners.length, asJson: JSON.stringify(corners).length, troubles };
  }, [shader, shape, Number(cubes)]);
  await page.screenshot({ path: picture });
  console.log(said);
  await browser.close();
  server.close();
})();
