<script setup lang="ts">
import { computed, ref } from 'vue'

const props = defineProps<{ component: string }>()
const loaded = ref(false)
const demoSrc = computed(() => {
  const base = import.meta.env.BASE_URL.replace(/\/$/, '')
  return `${base}/demo/?component=${encodeURIComponent(props.component)}&embedded=1`
})
</script>

<template>
  <div class="demo">
    <div class="demo-head">
      <span class="demo-kicker">Example</span>
      <span class="demo-live"><i></i>Rust &amp; WASM</span>
    </div>
    <div class="demo-window">
      <div class="demo-bar">
        <span class="demo-lights" aria-hidden="true">
          <i class="red"></i><i class="yellow"></i><i class="green-dot"></i>
        </span>
        <span class="demo-title">{{ component }} — fluent-gpui-component</span>
      </div>
      <div class="demo-body">
        <button v-if="!loaded" class="demo-load" type="button" @click="loaded = true">
          <span>加载示例</span>
          <span class="demo-size">WebAssembly · 约 24 MB</span>
        </button>
        <iframe
          v-else
          class="demo-frame"
          :src="demoSrc"
          :title="`Fluent GPUI ${component} example`"
          loading="lazy"
        ></iframe>
      </div>
    </div>
  </div>
</template>

<style scoped>
.demo {
  margin: 24px 0 36px;
}

.demo-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
  font-family: var(--vp-font-family-mono);
  font-size: 10.5px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--vp-c-text-3);
}

.demo-live {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 10px;
}

.demo-live i {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #22c55e;
}

.demo-window {
  overflow: hidden;
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  background: var(--vp-c-bg);
  box-shadow:
    0 1px 2px rgba(0, 0, 0, 0.04),
    0 18px 40px -24px rgba(0, 0, 0, 0.28);
}

.demo-bar {
  position: relative;
  display: flex;
  align-items: center;
  height: 34px;
  padding: 0 12px;
  border-bottom: 1px solid var(--vp-c-divider);
  background: var(--vp-c-bg-alt);
}

.demo-lights {
  display: inline-flex;
  gap: 6px;
}

.demo-lights i {
  width: 10px;
  height: 10px;
  border-radius: 50%;
}

.red { background: #ff5f57; }
.yellow { background: #febc2e; }
.green-dot { background: #28c840; }

.demo-title {
  position: absolute;
  left: 50%;
  transform: translateX(-50%);
  max-width: 70%;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-size: 11.5px;
  color: var(--vp-c-text-3);
}

.demo-body {
  position: relative;
  height: 480px;
  background: var(--vp-c-bg-soft);
}

.demo-load {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  width: 100%;
  border: 0;
  background: transparent;
  color: var(--vp-c-text-1);
  font: inherit;
  cursor: pointer;
}

.demo-load > span:first-child {
  padding: 8px 16px;
  border: 1px solid var(--vp-c-border);
  border-radius: 6px;
  background: var(--vp-c-bg);
  font-size: 13px;
  font-weight: 500;
}

.demo-load:hover > span:first-child {
  border-color: var(--vp-c-text-2);
}

.demo-size {
  font-family: var(--vp-font-family-mono);
  font-size: 10.5px;
  color: var(--vp-c-text-3);
}

.demo-frame {
  display: block;
  width: 100%;
  height: 100%;
  border: 0;
  background: var(--vp-c-bg-soft);
}
</style>
