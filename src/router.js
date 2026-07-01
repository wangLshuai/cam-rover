import {createRouter,createWebHistory} from 'vue-router'
import Home from  './Home.vue';
import Set from './Set.vue'

const routes = [
    {
        path:'/',
        name: 'Home',
        component:Home
    },
    {
        path:'/set',
        name: 'Set',
        component: Set
    }
]

const router = createRouter({
  history: createWebHistory(), // 注意：Tauri 生产环境使用 file:// 协议，若遇到问题可尝试 createWebHashHistory()
  routes
});

export default router;