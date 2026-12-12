//! Embedded & IoT starters (the Embedded edition only, see
//! [`super::STARTERS`]): Arduino via PlatformIO, ESP-IDF, STM32 with CMake,
//! Rust on Cortex-M and the Raspberry Pi Pico SDK. Each one builds with its
//! vendor tool; flashing is the Flash tool window's job (explicit click).

use super::Starter;

pub static STARTERS: &[Starter] = &[
    Starter {
        title: "Arduino Sketch (PlatformIO)",
        subtitle: "C++ · Arduino framework · platformio.ini",
        language: "C++",
        build: "PlatformIO",
        default_name: "blink",
        files: &[
            (
                "platformio.ini",
                r##"; {{name}}: PlatformIO project (https://docs.platformio.org)
; Build: pio run    Upload: pio run -t upload    Monitor: Serial Monitor window

[env:uno]
platform = atmelavr
board = uno
framework = arduino
monitor_speed = 115200

[env:esp32dev]
platform = espressif32
board = esp32dev
framework = arduino
monitor_speed = 115200
"##,
            ),
            (
                "src/main.cpp",
                r##"// {{name}}: blink the built-in LED and report over serial.
#include <Arduino.h>

#ifndef LED_BUILTIN
#define LED_BUILTIN 2
#endif

static unsigned long last = 0;
static bool on = false;

void setup() {
    pinMode(LED_BUILTIN, OUTPUT);
    Serial.begin(115200);
    Serial.println("{{name}} started");
}

void loop() {
    const unsigned long now = millis();
    if (now - last >= 500) {
        last = now;
        on = !on;
        digitalWrite(LED_BUILTIN, on ? HIGH : LOW);
        Serial.print("led=");
        Serial.println(on ? "on" : "off");
    }
}
"##,
            ),
            ("include/README", "Project headers go here.\n"),
            (
                "lib/README",
                "Private libraries go here (one folder each).\n",
            ),
        ],
        tests: &[(
            "test/test_blink/test_main.cpp",
            r##"#include <unity.h>

void test_truth(void) { TEST_ASSERT_TRUE(1 + 1 == 2); }

int main(int, char **) {
    UNITY_BEGIN();
    RUN_TEST(test_truth);
    return UNITY_END();
}
"##,
        )],
        run: Some("pio run"),
        test_run: Some("pio test -e native"),
        gitignore: ".pio/\n.vscode/\n",
        main: "src/main.cpp",
    },
    Starter {
        title: "ESP-IDF App",
        subtitle: "C · ESP32 · FreeRTOS task · idf.py",
        language: "C",
        build: "ESP-IDF",
        default_name: "esp-app",
        files: &[
            (
                "CMakeLists.txt",
                r##"cmake_minimum_required(VERSION 3.16)
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
project({{snake}})
"##,
            ),
            (
                "main/CMakeLists.txt",
                "idf_component_register(SRCS \"main.c\" INCLUDE_DIRS \".\")\n",
            ),
            (
                "main/main.c",
                r##"// {{name}}: an ESP-IDF app with one FreeRTOS task.
#include <stdio.h>
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "esp_log.h"

static const char *TAG = "{{snake}}";

static void heartbeat(void *arg) {
    (void)arg;
    unsigned n = 0;
    for (;;) {
        ESP_LOGI(TAG, "heartbeat %u", n++);
        vTaskDelay(pdMS_TO_TICKS(1000));
    }
}

void app_main(void) {
    ESP_LOGI(TAG, "{{name}} started");
    xTaskCreate(heartbeat, "heartbeat", 2048, NULL, 5, NULL);
}
"##,
            ),
            (
                "sdkconfig.defaults",
                "CONFIG_ESPTOOLPY_FLASHSIZE_4MB=y\nCONFIG_LOG_DEFAULT_LEVEL_INFO=y\n",
            ),
        ],
        tests: &[],
        run: Some("idf.py build"),
        test_run: None,
        gitignore: "build/\nsdkconfig\nsdkconfig.old\n",
        main: "main/main.c",
    },
    Starter {
        title: "STM32 CMake Firmware",
        subtitle: "C · Cortex-M · arm-none-eabi-gcc · linker script",
        language: "C",
        build: "CMake",
        default_name: "stm32-firmware",
        files: &[
            (
                "CMakeLists.txt",
                r##"cmake_minimum_required(VERSION 3.20)
set(CMAKE_TOOLCHAIN_FILE ${CMAKE_CURRENT_SOURCE_DIR}/cmake/arm-none-eabi.cmake)
project({{snake}} C ASM)

set(MCU_FLAGS -mcpu=cortex-m4 -mthumb -mfloat-abi=hard -mfpu=fpv4-sp-d16)
add_executable({{snake}}.elf src/main.c src/startup.c)
target_compile_options({{snake}}.elf PRIVATE ${MCU_FLAGS} -O2 -g -Wall -ffunction-sections -fdata-sections)
target_link_options({{snake}}.elf PRIVATE ${MCU_FLAGS} -T${CMAKE_CURRENT_SOURCE_DIR}/stm32f4.ld
    -nostartfiles -Wl,--gc-sections -Wl,-Map=${CMAKE_BINARY_DIR}/{{snake}}.map --specs=nano.specs)
add_custom_command(TARGET {{snake}}.elf POST_BUILD
    COMMAND ${CMAKE_OBJCOPY} -O binary {{snake}}.elf {{snake}}.bin
    COMMAND ${CMAKE_SIZE} -A {{snake}}.elf)
"##,
            ),
            (
                "cmake/arm-none-eabi.cmake",
                r##"set(CMAKE_SYSTEM_NAME Generic)
set(CMAKE_SYSTEM_PROCESSOR arm)
set(CMAKE_C_COMPILER arm-none-eabi-gcc)
set(CMAKE_ASM_COMPILER arm-none-eabi-gcc)
set(CMAKE_OBJCOPY arm-none-eabi-objcopy)
set(CMAKE_SIZE arm-none-eabi-size)
set(CMAKE_TRY_COMPILE_TARGET_TYPE STATIC_LIBRARY)
"##,
            ),
            (
                "stm32f4.ld",
                r##"/* STM32F401: 256K flash, 64K RAM. Adjust for your part. */
ENTRY(Reset_Handler)
MEMORY
{
  FLASH (rx)  : ORIGIN = 0x08000000, LENGTH = 256K
  RAM   (rwx) : ORIGIN = 0x20000000, LENGTH = 64K
}
_estack = ORIGIN(RAM) + LENGTH(RAM);
SECTIONS
{
  .isr_vector : { KEEP(*(.isr_vector)) } > FLASH
  .text : { *(.text*) *(.rodata*) . = ALIGN(4); _etext = .; } > FLASH
  _sidata = LOADADDR(.data);
  .data : { _sdata = .; *(.data*) . = ALIGN(4); _edata = .; } > RAM AT > FLASH
  .bss : { _sbss = .; *(.bss*) *(COMMON) . = ALIGN(4); _ebss = .; } > RAM
}
"##,
            ),
            (
                "src/startup.c",
                r##"// Minimal Cortex-M startup: copy .data, zero .bss, call main.
#include <stdint.h>

extern uint32_t _sidata, _sdata, _edata, _sbss, _ebss, _estack;
int main(void);

void Reset_Handler(void) {
    uint32_t *src = &_sidata;
    for (uint32_t *dst = &_sdata; dst < &_edata;) *dst++ = *src++;
    for (uint32_t *dst = &_sbss; dst < &_ebss;) *dst++ = 0;
    main();
    for (;;) {}
}

void Default_Handler(void) { for (;;) {} }

__attribute__((section(".isr_vector"), used))
static void (*const vectors[])(void) = {
    (void (*)(void))(&_estack),
    Reset_Handler,
    Default_Handler, /* NMI */
    Default_Handler, /* HardFault */
};
"##,
            ),
            (
                "src/main.c",
                r##"// {{name}}: toggle PA5 (the Nucleo LED) with a busy-wait delay.
#include <stdint.h>

#define RCC_AHB1ENR (*(volatile uint32_t *)0x40023830u)
#define GPIOA_MODER (*(volatile uint32_t *)0x40020000u)
#define GPIOA_ODR   (*(volatile uint32_t *)0x40020014u)

static void delay(volatile uint32_t n) { while (n--) {} }

int main(void) {
    RCC_AHB1ENR |= 1u << 0;                           /* GPIOA clock */
    GPIOA_MODER = (GPIOA_MODER & ~(3u << 10)) | (1u << 10); /* PA5 output */
    for (;;) {
        GPIOA_ODR ^= 1u << 5;
        delay(400000);
    }
}
"##,
            ),
        ],
        tests: &[],
        run: Some("sh -c \"cmake -B build -G Ninja && cmake --build build\""),
        test_run: None,
        gitignore: "build/\n",
        main: "src/main.c",
    },
    Starter {
        title: "Rust Embedded (Cortex-M)",
        subtitle: "Rust · no_std · cortex-m-rt · probe-rs",
        language: "Rust",
        build: "Cargo",
        default_name: "firmware",
        files: &[
            (
                "Cargo.toml",
                r##"[package]
name = "{{kebab}}"
version = "0.1.0"
edition = "2024"

[dependencies]
cortex-m = { version = "0.7", features = ["critical-section-single-core"] }
cortex-m-rt = "0.7"
panic-halt = "1"

[profile.release]
debug = true
lto = true
opt-level = "s"
"##,
            ),
            (
                ".cargo/config.toml",
                r##"[build]
target = "thumbv7em-none-eabihf"

[target.thumbv7em-none-eabihf]
runner = "probe-rs run --chip STM32F401RETx"
rustflags = ["-C", "link-arg=-Tlink.x"]
"##,
            ),
            (
                "memory.x",
                "MEMORY\n{\n  FLASH : ORIGIN = 0x08000000, LENGTH = 256K\n  RAM : ORIGIN = 0x20000000, LENGTH = 64K\n}\n",
            ),
            (
                "src/main.rs",
                r##"//! {{name}}: count SysTick ticks in a no_std Cortex-M program.
#![no_std]
#![no_main]

use cortex_m::peripheral::syst::SystClkSource;
use cortex_m_rt::entry;
use panic_halt as _;

#[entry]
fn main() -> ! {
    let p = cortex_m::Peripherals::take().unwrap();
    let mut syst = p.SYST;
    syst.set_clock_source(SystClkSource::Core);
    syst.set_reload(16_000_000 / 1000 - 1); // 1 ms at 16 MHz
    syst.clear_current();
    syst.enable_counter();
    let mut ms: u32 = 0;
    loop {
        if syst.has_wrapped() {
            ms = ms.wrapping_add(1);
        }
        cortex_m::asm::nop();
        let _ = ms;
    }
}
"##,
            ),
        ],
        tests: &[],
        run: Some("cargo build --release"),
        test_run: None,
        gitignore: "target/\n",
        main: "src/main.rs",
    },
    Starter {
        title: "Raspberry Pi Pico (Pico SDK)",
        subtitle: "C · RP2040 · pico-sdk · USB serial",
        language: "C",
        build: "CMake",
        default_name: "pico-app",
        files: &[
            (
                "CMakeLists.txt",
                r##"cmake_minimum_required(VERSION 3.13)
# Needs PICO_SDK_PATH; copy pico_sdk_import.cmake from the SDK's external/.
include($ENV{PICO_SDK_PATH}/external/pico_sdk_import.cmake)
project({{snake}} C CXX ASM)
pico_sdk_init()

add_executable({{snake}} src/main.c)
target_link_libraries({{snake}} pico_stdlib)
pico_enable_stdio_usb({{snake}} 1)
pico_enable_stdio_uart({{snake}} 0)
pico_add_extra_outputs({{snake}})
"##,
            ),
            (
                "src/main.c",
                r##"// {{name}}: blink the Pico LED and print over USB serial.
#include <stdio.h>
#include "pico/stdlib.h"

int main(void) {
    stdio_init_all();
#ifdef PICO_DEFAULT_LED_PIN
    gpio_init(PICO_DEFAULT_LED_PIN);
    gpio_set_dir(PICO_DEFAULT_LED_PIN, GPIO_OUT);
#endif
    unsigned n = 0;
    while (true) {
#ifdef PICO_DEFAULT_LED_PIN
        gpio_put(PICO_DEFAULT_LED_PIN, n & 1);
#endif
        printf("{{name}} tick %u\n", n++);
        sleep_ms(500);
    }
}
"##,
            ),
        ],
        tests: &[],
        run: Some("sh -c \"cmake -B build && cmake --build build\""),
        test_run: None,
        gitignore: "build/\n",
        main: "src/main.c",
    },
];
