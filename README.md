# Tauri + Vue 3 learn


# build

## 环境
安装 npm，rust，webkit2gtk。

安装 npm 包
npm install
## 桌面

直接运行
npm run tauri dev
打包
npm run tauri build

## andoroid
先安装 android-studio，然后在 Android Studio 中安装 Android SDK Platform, NDK, Anroid SDK Build-Tools。
### debug 
-t 指定构建目标，默认是编译全部 rustup target list 的已经安装的目标
npm run tauri android build -- --debug -t x86_64

### release
release 没有自动签名，需要生成密钥,下面的命令会要求设置两个访问 password,没有-keypass参数，默认库与 key 使用同一个 password，仅需运行一次
keytool -genkey -v \
  -keystore ~/.android/tauri-app-release.keystore \
  -keyalg RSA \
  -keysize 2048 \
  -validity 10000 \
  -alias tauri-app

build 时需要指定 password
export TAURI_ANDROID_KEYSTORE_PATH=$HOME/.android/tauri-app-release.keystore
export TAURI_ANDROID_KEY_ALIAS="tauri-app"
export TAURI_ANDROID_KEYSTORE_PASSWORD="[STORE_PASSWD]"
export TAURI_ANDROID_KEY_PASSWORD="[KEY_PASSWD]"

npm run tauri android build

### 运行
启动 android-studio 的虚拟机,执行下面的命令安装 apk 到虚拟机
adb install src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk