import DefaultTheme from 'vitepress/theme'
import WasmDemo from './WasmDemo.vue'
import './custom.css'

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component('WasmDemo', WasmDemo)
  },
}
