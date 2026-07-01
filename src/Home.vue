<!-- src/App.vue -->
<template>
    <div id="home">
        <a-button id="set" type="ghost" @click="gotoSet">
            <template #icon>
                <SettingOutlined></SettingOutlined>
            </template>
        </a-button>

        <div>
            <p> home page </p>
        </div>
    </div>
</template>

<script setup lang="ts">
import { SettingOutlined } from '@ant-design/icons-vue';
import { useRouter } from 'vue-router';

const router = useRouter()

function gotoSet() {
    router.push('/set')
}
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