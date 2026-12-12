<script setup lang="ts">
import { computed, ref } from 'vue'

const props = defineProps<{ component: string }>()
const loaded = ref(false)
const demoSrc = computed(() => {
  const base = import.meta.env.BASE_URL.replace(/\/$/, '')
  return `${base}/demo/?component=${encodeURIComponent(props.component)}`
})
</script>

<template>
  <div class="wasm-demo">
    <button v-if="!loaded" class="wasm-demo-button" type="button" @click="loaded = true">
      加载 WASM 示例
    </button>
    <iframe
      v-else
      class="wasm-demo-frame"
      :src="demoSrc"
      :title="`Fluent GPUI ${component} WASM example`"
      loading="lazy"
    ></iframe>
    <p class="wasm-demo-note">
      本页仅渲染 {{ component }} 的示例，使用真实 GPUI WebAssembly 渲染；首次加载约 24 MB，之后会由浏览器缓存。
    </p>
  </div>
</template>

<style scoped>
.wasm-demo {
  margin: 20px 0;
  padding: 16px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 8px;
  background: var(--vp-c-bg-soft);
}

.wasm-demo-button {
  display: inline-flex;
  align-items: center;
  min-height: 32px;
  padding: 0 14px;
  border: 1px solid var(--vp-c-brand-1);
  border-radius: 4px;
  background: var(--vp-c-brand-1);
  color: #fff;
  font: inherit;
  cursor: pointer;
}

.wasm-demo-button:hover {
  background: var(--vp-c-brand-2);
}

.wasm-demo-frame {
  display: block;
  width: 100%;
  height: 560px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 6px;
  background: #f5f5f5;
}

.wasm-demo-note {
  margin: 8px 0 0;
  color: var(--vp-c-text-3);
  font-size: 12px;
}
</style>
