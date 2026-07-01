<template>
    <div id="comment">
        <a-button id="set" type="ghost" @click="gotoBack">
            <template #icon>
                <LeftOutlined />
            </template>
        </a-button>

        <p> set page </p>

    </div>
</template>

<script lang="ts" setup>
import { useRouter } from 'vue-router';
import { LeftOutlined } from '@ant-design/icons-vue';
const router = useRouter()
function gotoBack() {
    router.back()
}
</script>


<style>
#comment {
    text-align: center;
    background-color: #fcf8ec;
    min-height: 100dvh;
}
</style>