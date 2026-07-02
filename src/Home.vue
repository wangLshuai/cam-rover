<!-- src/App.vue -->
<template>
    <div id="home">
        <a-button id="set" type="ghost" @click="gotoSet">
            <template #icon>
                <SettingOutlined></SettingOutlined>
            </template>
        </a-button>

        <div>
            <a-input style="width: auto;" v-model:value="domainName">
            </a-input><a-button @click="resolve">解析</a-button>

            <p> ip: {{ ip }} </p>
            <a-button type="default" :disabled="status === 'processing'" @click="startTask">
                starttask
            </a-button>
            <a-progress :percent="progress"></a-progress>
            </br>
            <label>{{ status }}</label>
        </div>
    </div>
</template>

<script setup lang="ts">
import { invoke, Channel } from '@tauri-apps/api/core'
import { info, error } from '@tauri-apps/plugin-log'
import { SettingOutlined } from '@ant-design/icons-vue';
import { useRouter } from 'vue-router';
import { ref, watch, onMounted, onUnmounted } from 'vue';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

const router = useRouter()
function gotoSet() {
    router.push('/set')
}

const domainName = ref('')
const ip = ref('')
let timer: ReturnType<typeof setTimeout>

async function resolve() {
    await info(domainName.value)
    try {
        ip.value = await invoke('resolve_domain_name', { domain: domainName.value })
    } catch (e) {
        ip.value = e.toString()
    }
}


const onProgress = new Channel<number>()
onProgress.onmessage = async (chunk) => {
    await info(chunk.toString())
    console.log(chunk.toString())
}

invoke('stream_numbers', { channel: onProgress })

// rust event
const progress = ref(0)
const status = ref('start')

let unlistenProgress: UnlistenFn | null = null
let unlistenComplete: UnlistenFn | null = null

const startTask = async () => {
    status.value = 'processing';
    progress.value = 0;
    try {
        await invoke('start_long_task')
    } catch (error) {
        console.error('start task failed', error)
    }
}

onMounted(async () => {
    unlistenProgress = await listen<number>('progress-update', (event) => {
        console.log("progress: " + event.payload)
        progress.value = event.payload
    })
    unlistenComplete = await listen('task-complete', async (event) => {
        await info("complete")
        progress.value = 100
        status.value = "complete"
    })
})

onUnmounted(() => {
    unlistenProgress?.()
    unlistenComplete?.()
})

</script>


<style>
#home {
    text-align: center;
    background-color: #fcf8ec;
    min-height: 100dvh;
}

#set {
    display: block;
    margin-left: 5pt;
    /* text-align: left; */
}
</style>