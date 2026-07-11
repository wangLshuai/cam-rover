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
            </br>
            <a-button type="default" @click="recv_image">recv</a-button>
        </div>
        <div>
            <img :src="currentFrame" alt="video" />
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

const domainName = ref('esp32-cam.local')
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

// invoke('stream_numbers', { channel: onProgress })


const currentFrame = ref<string | null>(null)
const onMessage = new Channel<Uint8Array>()
onMessage.onmessage = async (message) => {

    if (currentFrame.value) {
        URL.revokeObjectURL(currentFrame.value)
    }

    let uint8Array: Uint8Array;
    if (message instanceof Uint8Array) {
        uint8Array = message;
    } else if (typeof message === 'object' && message !== null) {
        uint8Array = new Uint8Array(Object.values(message));
    } else {
        console.error('收到无法识别的消息类型:', typeof message);
        return;
    }
    if (uint8Array[0] !== 0xFF || uint8Array[1] !== 0xD8 || uint8Array[2] !== 0xFF) {
        await info("警告: 接收到的数据不是有效的 JPEG 格式！");
    }

    const blob = new Blob([uint8Array], { type: 'image/jpeg' })
    currentFrame.value = URL.createObjectURL(blob)

    // const base64 = btoa(String.fromCharCode.apply(null, message));
    // currentFrame.value = `data:image/jpeg;base64,${base64}`;
}

async function recv_image() {
    try {
        await invoke('receive_image_form_rover', { addr: ip.value + ":3488", channel: onMessage })
    } catch (error) {
        await info(error)
    }
}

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