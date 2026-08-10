<script setup lang="ts">
import { ref, computed, nextTick, onUnmounted } from 'vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Kbd, KbdGroup } from '@/components/ui/kbd';
import { HotkeyUtils } from '@/lib/utils/hotkey';
import { ShortcutService } from '@/lib/services/shortcut';
import { ShortcutType } from '@/lib/models';
import { ToastUtils } from '@/lib/utils';
import { useConfigStore } from '@/stores/config';
import { motion } from 'motion-v';
import { useI18n } from '@/lib/i18n/composable';
import { SquarePen, Check, X, Trash2 } from '@lucide/vue';
import { events as keyhookEvents, type KeyEventPayload } from '@tauri-keyhook';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { createLogger } from '@/lib/utils/logger';

const { t } = useI18n();
const configStore = useConfigStore();
const logger = createLogger('ShortcutCard');

interface Props {
  shortcutType: ShortcutType;
  title?: string;
  description?: string;
  animationDelay?: number;
  isMac?: boolean;
  showDelete?: boolean;
  disableAnimation?: boolean;
  compact?: boolean;
  inputWidth?: string;
}

const props = withDefaults(defineProps<Props>(), {
  title: '',
  description: '',
  animationDelay: 0,
  isMac: false,
  showDelete: false,
  disableAnimation: false,
  compact: false,
  inputWidth: 'w-80',
});

const currentKeys = computed(() => {
  const item = configStore.shortcutItems.find(item => item.id === props.shortcutType);
  return item?.keys || [];
});

const isEditing = ref(false);
const editingKeys = ref<Set<string>>(new Set());
const physicallyHeld = ref<Set<string>>(new Set());
const inputRef = ref<any>(null);

let keyhookUnlisten: UnlistenFn | null = null;

const displayKeys = computed(() => {
  if (editingKeys.value.size === 0) return '';
  return Array.from(editingKeys.value)
    .map(k => HotkeyUtils.getDisplaySymbol(k))
    .join(' + ');
});

// WebView keyboard events do not reliably expose the macOS Fn key, so the
// native key hook supplements normal input events for this one key only.
function handleKeyhookEvent(event: { payload: KeyEventPayload }) {
  const { rawCode, eventType } = event.payload;
  const keyName = HotkeyUtils.mapRawToName(rawCode, props.isMac);

  if (!keyName) return;

  if (keyName !== 'Fn') return;

  if (eventType === 'down') {
    if (physicallyHeld.value.size === 0) {
      editingKeys.value.clear();
    }
    physicallyHeld.value.add(keyName);
    editingKeys.value.add(keyName);

    if (editingKeys.value.size > 3) {
      const arr = Array.from(editingKeys.value);
      editingKeys.value.clear();
      arr.slice(0, 3).forEach(key => editingKeys.value.add(key));
    }
  } else if (eventType === 'up') {
    physicallyHeld.value.delete(keyName);
  }
}

async function startEdit() {
  // Pause active global shortcuts while the editor captures the replacement.
  ShortcutService.setPaused(true);
  isEditing.value = true;
  editingKeys.value = new Set();
  physicallyHeld.value = new Set();

  try {
    keyhookUnlisten = await keyhookEvents.keyEventPayload.listen(handleKeyhookEvent);

    await nextTick();
    const input = inputRef.value;
    if (input) {
      if (input.$el && typeof input.$el.focus === 'function') {
        input.$el.focus();
      } else if (typeof input.focus === 'function') {
        input.focus();
      }
    }
  } catch (error) {
    logger.error('Failed to start shortcut capture', { error, shortcutType: props.shortcutType });
    cancelEdit();
    ToastUtils.error(t('settings.shortcut.shortcutSetFailed').value);
  }
}

function cancelEdit() {
  isEditing.value = false;
  editingKeys.value = new Set();
  physicallyHeld.value = new Set();
  ShortcutService.setPaused(false);

  if (keyhookUnlisten) {
    keyhookUnlisten();
    keyhookUnlisten = null;
  }
}

onUnmounted(() => {
  if (isEditing.value) {
    ShortcutService.setPaused(false);
  }
  if (keyhookUnlisten) {
    keyhookUnlisten();
    keyhookUnlisten = null;
  }
});

function onInputKeyDown(e: KeyboardEvent) {
  HotkeyUtils.handleKeyDown(e, physicallyHeld.value, editingKeys.value, props.isMac);
}

function onInputKeyUp(e: KeyboardEvent) {
  HotkeyUtils.handleKeyUp(e, physicallyHeld.value, props.isMac);
}

async function saveEdit() {
  const newKeys = HotkeyUtils.setToArray(editingKeys.value);

  if (newKeys.length > 0 && !HotkeyUtils.isValidShortcut(newKeys)) {
    ToastUtils.error(t('settings.shortcut.shortcutMustHaveModifier').value);
    return;
  }

  try {
    if (props.shortcutType === ShortcutType.PushToTalk) {
      await ShortcutService.updatePressTalkKeys(newKeys);
    } else if (props.shortcutType === ShortcutType.ToggleToTalk) {
      await ShortcutService.updateToggleTalkKeys(newKeys);
    }

    const item = configStore.shortcutItems.find(item => item.id === props.shortcutType);
    if (item) {
      item.keys = newKeys;
    }

    cancelEdit();
  } catch (error) {
    logger.error('Failed to save shortcut', { error, shortcutType: props.shortcutType });
    ToastUtils.error(t('settings.shortcut.shortcutSetFailed').value);
  }
}

async function handleDelete() {
  try {
    if (props.shortcutType === ShortcutType.PushToTalk) {
      await ShortcutService.updatePressTalkKeys([]);
    } else if (props.shortcutType === ShortcutType.ToggleToTalk) {
      await ShortcutService.updateToggleTalkKeys([]);
    }

    const item = configStore.shortcutItems.find(item => item.id === props.shortcutType);
    if (item) {
      item.keys = [];
    }
  } catch (error) {
    logger.error('Failed to clear shortcut', { error, shortcutType: props.shortcutType });
    ToastUtils.error(t('settings.shortcut.clearFailed').value);
  }
}

const containerClass = computed(() => {
  const item = configStore.shortcutItems.find(item => item.id === props.shortcutType);
  const v =
    item && item.keys.length > 0
      ? 'border-primary bg-primary/5 ring-1 ring-primary/20'
      : 'border-border hover:bg-muted/30';
  return v;
});
</script>

<template>
  <div v-if="compact" class="flex items-center gap-2">
    <template v-if="isEditing">
      <div class="relative">
        <Input
          ref="inputRef"
          :value="displayKeys"
          :class="['h-9 tracking-tight text-center pr-14', inputWidth]"
          :placeholder="t('settings.shortcut.pressKey').value"
          readonly
          @keydown="onInputKeyDown"
          @keyup="onInputKeyUp"
          @blur="cancelEdit"
        />
        <div class="absolute right-1 top-1 flex gap-0.5">
          <Button
            size="icon"
            variant="ghost"
            class="h-7 w-7 rounded-full hover:bg-muted text-muted-foreground hover:text-destructive"
            :title="t('common.cancel').value"
            @mousedown.prevent
            @click="cancelEdit"
          >
            <X class="w-4 h-4" />
          </Button>
          <Button
            size="icon"
            variant="ghost"
            class="h-7 w-7 rounded-full hover:bg-muted text-green-500 hover:text-green-600"
            :title="t('common.save').value"
            @mousedown.prevent
            @click="saveEdit"
          >
            <Check class="w-4 h-4" />
          </Button>
        </div>
      </div>
    </template>

    <template v-else>
      <div v-if="currentKeys.length > 0" class="flex gap-1">
        <KbdGroup>
          <Kbd
            v-for="key in currentKeys"
            :key="key"
            class="h-8 min-w-8 px-2 border-2 border-border rounded-sm text-foreground font-medium"
          >
            {{ HotkeyUtils.getDisplaySymbol(key) }}
          </Kbd>
        </KbdGroup>
      </div>
      <span v-else class="text-xs text-muted-foreground italic px-2">{{ t('common.notSet').value }}</span>

      <div class="flex gap-1">
        <Button
          size="icon"
          variant="ghost"
          class="h-8 w-8 text-muted-foreground"
          :title="t('settings.shortcut.editShortcut').value"
          @click="startEdit"
        >
          <SquarePen class="w-4 h-4" />
        </Button>
        <Button
          v-if="showDelete && currentKeys.length > 0"
          size="icon"
          variant="ghost"
          class="h-8 w-8 text-muted-foreground hover:text-destructive"
          :title="t('settings.shortcut.clearShortcut').value"
          @click="handleDelete"
        >
          <Trash2 class="w-4 h-4" />
        </Button>
      </div>
    </template>
  </div>

  <component
    :is="disableAnimation ? 'div' : motion.div"
    v-else
    class="p-4 rounded-xl bg-muted/30 border"
    :class="containerClass"
    :initial="disableAnimation ? undefined : { opacity: 0, y: 20 }"
    :animate="disableAnimation ? undefined : { opacity: 1, y: 0 }"
    :transition="disableAnimation ? undefined : { delay: animationDelay }"
  >
    <div class="flex items-center justify-between mb-3">
      <div>
        <div class="text-sm font-medium text-primary">{{ title }}</div>
        <div class="text-xs text-muted-foreground">{{ description }}</div>
      </div>
    </div>

    <div v-if="isEditing" class="relative">
      <Input
        ref="inputRef"
        :value="displayKeys"
        class="h-10 text-sm tracking-tight text-center pr-16 rounded-lg"
        :placeholder="t('settings.shortcut.pressKey').value"
        readonly
        @keydown="onInputKeyDown"
        @keyup="onInputKeyUp"
        @blur="cancelEdit"
      />
      <div class="absolute right-1 top-1 flex gap-0.5">
        <Button
          size="icon"
          variant="ghost"
          class="h-8 w-8 rounded-full hover:bg-muted text-muted-foreground hover:text-destructive"
          :title="t('common.cancel').value"
          @mousedown.prevent
          @click="cancelEdit"
        >
          <X class="w-4 h-4" />
        </Button>
        <Button
          size="icon"
          variant="ghost"
          class="h-8 w-8 rounded-full hover:bg-muted text-green-500 hover:text-green-600"
          :title="t('common.save').value"
          @mousedown.prevent
          @click="saveEdit"
        >
          <Check class="w-4 h-4" />
        </Button>
      </div>
    </div>

    <div v-else class="flex items-center justify-between">
      <div v-if="currentKeys.length > 0">
        <KbdGroup>
          <Kbd
            v-for="key in currentKeys"
            :key="key"
            class="text-sm h-8 min-w-8 p-2 border border-primary/50 text-foreground font-medium"
          >
            {{ HotkeyUtils.getDisplaySymbol(key) }}
          </Kbd>
        </KbdGroup>
      </div>
      <span v-else class="text-muted-foreground text-sm italic">{{ t('common.notSet').value }}</span>

      <div class="flex gap-1">
        <Button
          size="icon"
          variant="ghost"
          class="h-8 w-8 text-muted-foreground"
          :title="currentKeys.length > 0 ? t('onboarding.modify').value : t('onboarding.set').value"
          @click="startEdit"
        >
          <SquarePen class="w-4 h-4" />
        </Button>
        <Button
          v-if="showDelete && currentKeys.length > 0"
          size="icon"
          variant="ghost"
          class="h-8 w-8 text-muted-foreground hover:text-destructive"
          :title="t('settings.shortcut.clearShortcut').value"
          @click="handleDelete"
        >
          <Trash2 class="w-4 h-4" />
        </Button>
      </div>
    </div>
  </component>
</template>
