const messages={
 en:'Unable to open OpenCC. Check the plugin installation.',
 zh:'无法打开 OpenCC，请检查插件安装。',
 de:'OpenCC kann nicht geöffnet werden. Prüfen Sie die Plugin-Installation.',
 es:'No se puede abrir OpenCC. Comprueba la instalación del complemento.',
 fr:'Impossible d’ouvrir OpenCC. Vérifiez l’installation de l’extension.',
 ja:'OpenCC を開けません。プラグインのインストールを確認してください。',
 ko:'OpenCC를 열 수 없습니다. 플러그인 설치를 확인하세요.',
 ru:'Не удалось открыть OpenCC. Проверьте установку плагина.'
};
export function entryFailureMessage(presentation){return presentation?.source==='autosubs'&&presentation?.resolution==='host-i18next'?(messages[presentation.uiLocale]??messages.en):messages.en;}

