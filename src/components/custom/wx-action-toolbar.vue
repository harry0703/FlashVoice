<script setup lang="ts">
import { ref } from 'vue';
import { Button } from '@/components/ui/button';
import { Copy, Trash, Play, Square, Check, Sparkles, FolderOpen } from '@lucide/vue';
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip';
import { Helper } from '@/lib/utils';
import { FileUtils } from '@/lib/utils/file';
import { useI18n } from '@/lib/i18n';

const { t } = useI18n();

const props = withDefaults(
  defineProps<{
    id: string;
    text?: string;
    playingId?: string | null;
    filePath?: string;
    showCopy?: boolean;
    showPlay?: boolean;
    showCorrection?: boolean;
    showDelete?: boolean;
    disableCopy?: boolean;
    disablePlay?: boolean;
    disableCorrection?: boolean;
    disableDelete?: boolean;
    showRevealInDir?: boolean;
    disableRevealInDir?: boolean;
    alwaysShow?: boolean;
  }>(),
  {
    text: '',
    playingId: null,
    filePath: '',
    showCopy: true,
    showPlay: true,
    showCorrection: true,
    showDelete: true,
    disableCopy: false,
    disablePlay: false,
    disableCorrection: false,
    disableDelete: false,
    showRevealInDir: false,
    disableRevealInDir: false,
    alwaysShow: false,
  }
);

const emit = defineEmits<{
  (e: 'play', id: string): void;
  (e: 'correction', id: string): void;
  (e: 'delete', id: string): void;
  (e: 'revealInDir', filePath: string): void;
}>();

const copied = ref(false);

function handleCopy() {
  if (!props.text) return;
  Helper.copyToClipboard(props.text, {
    copiedCallback: () => {
      copied.value = true;
    },
    resetCallback: () => {
      copied.value = false;
    },
  });
}

function handlePlay() {
  emit('play', props.id);
}

function handleCorrection() {
  emit('correction', props.id);
}

function handleDelete() {
  emit('delete', props.id);
}

function handleRevealInDir() {
  if (!props.filePath) return;
  FileUtils.revealItemInDir(props.filePath);
  emit('revealInDir', props.filePath);
}
</script>

<template>
  <div class="flex gap-2 shrink-0 text-muted-foreground">
    <TooltipProvider>
      <Tooltip v-if="showCopy">
        <TooltipTrigger as-child>
          <Button
            variant="ghost"
            size="icon"
            class="font-light invisible group-hover:visible w-8 h-8 rounded-full"
            :class="{ visible: alwaysShow }"
            :disabled="disableCopy || !text"
            @click.stop="handleCopy"
          >
            <Copy v-if="!copied" class="w-3 h-3" />
            <Check v-else class="w-3 h-3" />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <p>
            {{ copied ? t('common.copied').value : t('common.copy').value }}
          </p>
        </TooltipContent>
      </Tooltip>
      <Tooltip v-if="showCorrection">
        <TooltipTrigger as-child>
          <Button
            variant="ghost"
            size="icon"
            class="font-light invisible group-hover:visible w-8 h-8 prevent-copy rounded-full"
            :class="{ visible: alwaysShow }"
            :disabled="disableCorrection"
            @click.stop="handleCorrection"
          >
            <Sparkles class="w-3 h-3" />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <p>{{ t('components.actionToolbar.aiCorrection').value }}</p>
        </TooltipContent>
      </Tooltip>
      <Tooltip v-if="showPlay">
        <TooltipTrigger as-child>
          <Button
            variant="ghost"
            size="icon"
            class="font-light invisible group-hover:visible w-8 h-8 prevent-copy rounded-full"
            :class="{ visible: alwaysShow }"
            :disabled="disablePlay"
            @click.stop="handlePlay"
          >
            <Play v-if="playingId !== id" class="w-3 h-3" />
            <Square v-else class="w-3 h-3" />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <p>
            {{
              playingId === id
                ? t('components.actionToolbar.stopPlaying').value
                : t('components.actionToolbar.playRecording').value
            }}
          </p>
        </TooltipContent>
      </Tooltip>

      <Tooltip v-if="showRevealInDir">
        <TooltipTrigger as-child>
          <Button
            variant="ghost"
            size="icon"
            class="font-light invisible group-hover:visible w-8 h-8 prevent-copy rounded-full"
            :class="{ visible: alwaysShow }"
            @click.stop="handleRevealInDir"
          >
            <FolderOpen class="w-3 h-3" />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <p>{{ t('components.actionToolbar.revealInDir').value }}</p>
        </TooltipContent>
      </Tooltip>

      <Tooltip v-if="showDelete">
        <TooltipTrigger as-child>
          <Button
            variant="ghost"
            size="icon"
            class="font-light invisible group-hover:visible w-8 h-8 prevent-copy hover:text-destructive rounded-full"
            :class="{ visible: alwaysShow }"
            :disabled="disableDelete"
            @click.stop="handleDelete"
          >
            <Trash class="w-3 h-3" />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <p>{{ t('components.actionToolbar.deleteRecord').value }}</p>
        </TooltipContent>
      </Tooltip>
    </TooltipProvider>
  </div>
</template>
