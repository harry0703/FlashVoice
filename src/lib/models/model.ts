export interface SttModel {
  name: string;
  titleKey: string;
  filename: string;
  size: number;
  /** SHA-256 digest that prevents corrupted or replaced weights from entering local inference. */
  sha256: string;
  url: string;
  recommended: boolean;
  intelligence: number;
  realtime: number;
  /** i18n key for the model description. */
  descriptionKey: string;
}

export interface SttModelStatus {
  exists: boolean;
  valid: boolean;
  downloading: boolean;
  progress: number;
}

export const SttModels: SttModel[] = [
  {
    name: 'SenseVoice (High Accuracy)',
    filename: 'sense-voice-large.onnx',
    size: 937617178,
    sha256: '977016bd9c79f9eb343430b5cc305e07ab64d5212dff41b0dcfa1694bee9a8cb',
    intelligence: 6.0,
    realtime: 5.0,
    recommended: true,
    url: '',
    titleKey: 'models.senseVoiceLargeTitle',
    descriptionKey: 'models.senseVoiceLargeDescription',
  },
  {
    name: 'SenseVoice (Balanced)',
    filename: 'sense-voice-medium.onnx',
    size: 239233841,
    sha256: 'c71f0ce00bec95b07744e116345e33d8cbbe08cef896382cf907bf4b51a2cd51',
    intelligence: 5.5,
    realtime: 5.5,
    recommended: false,
    url: '',
    titleKey: 'models.senseVoiceMediumTitle',
    descriptionKey: 'models.senseVoiceMediumDescription',
  },
];
