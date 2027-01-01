applies_core = { $home ->
    [unnamed] Bilgisayarda CortexKit yeniden başlayınca geçerli olur
   *[other] { $home } bilgisayarında CortexKit yeniden başlayınca geçerli olur
}
applies_new_chats = Yeni sohbetlerde geçerli olur
applies_next = { $module ->
    [aft] { -agent-foundational-toolkit } bölümünün bir sonraki açılışında geçerli olur
    [astrocyte] { -spending-tracker } bölümünün bir sonraki açılışında geçerli olur
    [basal] { -automations } bölümünün bir sonraki açılışında geçerli olur
    [broca] { -model-runner } bölümünün bir sonraki açılışında geçerli olur
    [callosum] { -connected-devices } bölümünün bir sonraki açılışında geçerli olur
    [cerebellum] { -browser-and-computer-use } bölümünün bir sonraki açılışında geçerli olur
    [cingulate] { -approvals } bölümünün bir sonraki açılışında geçerli olur
    [ckbus] { -message-bus } bölümünün bir sonraki açılışında geçerli olur
    [claustrum] { -credential-vault } bölümünün bir sonraki açılışında geçerli olur
    [colliculus] { -voice-and-media } bölümünün bir sonraki açılışında geçerli olur
    [core] { -cortexkit } yazılımının bir sonraki açılışında geçerli olur
    [engram] { -backup-and-restore } bölümünün bir sonraki açılışında geçerli olur
    [entorhinal] { -fonsos-and-projects } bölümünün bir sonraki açılışında geçerli olur
    [fusiform] { -model-catalog } bölümünün bir sonraki açılışında geçerli olur
    [inspect] { -process-inspector } bölümünün bir sonraki açılışında geçerli olur
    [insula] { -usage-limits } bölümünün bir sonraki açılışında geçerli olur
    [magic_context] { -context-and-memory-manager } bölümünün bir sonraki açılışında geçerli olur
    [motor] { -remote-builds } bölümünün bir sonraki açılışında geçerli olur
    [nats_hub] { -message-bus-hub } bölümünün bir sonraki açılışında geçerli olur
    [nats_server] { -message-bus-server } bölümünün bir sonraki açılışında geçerli olur
    [occipital] { -chat-views } bölümünün bir sonraki açılışında geçerli olur
   *[other_service] { $service ->
            [unnamed] { -unnamed-service(case: "genitive") } bir sonraki açılışında geçerli olur
           *[other] “{ $service }” hizmetinin bir sonraki açılışında geçerli olur
        }
    [plexus] { -service-connections } bölümünün bir sonraki açılışında geçerli olur
    [prefrontal] { -agent-coordination } bölümünün bir sonraki açılışında geçerli olur
    [striatum] { -ai-model-routing } bölümünün bir sonraki açılışında geçerli olur
    [mcp] { -mcp-gateway } bölümünün bir sonraki açılışında geçerli olur
    [synapse] { -local-ai-engine } bölümünün bir sonraki açılışında geçerli olur
    [thalamus] { -third-party-harnesses } bölümünün bir sonraki açılışında geçerli olur
    [wernicke] { -chat-bots } bölümünün bir sonraki açılışında geçerli olur
}
applies_now = Hemen geçerli olur
applies_reconnect = { $module ->
    [aft] { -agent-foundational-toolkit } bölümü yeniden bağlanınca geçerli olur
    [astrocyte] { -spending-tracker } bölümü yeniden bağlanınca geçerli olur
    [basal] { -automations } bölümü yeniden bağlanınca geçerli olur
    [broca] { -model-runner } bölümü yeniden bağlanınca geçerli olur
    [callosum] { -connected-devices } bölümü yeniden bağlanınca geçerli olur
    [cerebellum] { -browser-and-computer-use } bölümü yeniden bağlanınca geçerli olur
    [cingulate] { -approvals } bölümü yeniden bağlanınca geçerli olur
    [ckbus] { -message-bus } bölümü yeniden bağlanınca geçerli olur
    [claustrum] { -credential-vault } bölümü yeniden bağlanınca geçerli olur
    [colliculus] { -voice-and-media } bölümü yeniden bağlanınca geçerli olur
    [core] { -cortexkit } yeniden bağlanınca geçerli olur
    [engram] { -backup-and-restore } bölümü yeniden bağlanınca geçerli olur
    [entorhinal] { -fonsos-and-projects } bölümü yeniden bağlanınca geçerli olur
    [fusiform] { -model-catalog } bölümü yeniden bağlanınca geçerli olur
    [inspect] { -process-inspector } bölümü yeniden bağlanınca geçerli olur
    [insula] { -usage-limits } bölümü yeniden bağlanınca geçerli olur
    [magic_context] { -context-and-memory-manager } bölümü yeniden bağlanınca geçerli olur
    [motor] { -remote-builds } bölümü yeniden bağlanınca geçerli olur
    [nats_hub] { -message-bus-hub } bölümü yeniden bağlanınca geçerli olur
    [nats_server] { -message-bus-server } bölümü yeniden bağlanınca geçerli olur
    [occipital] { -chat-views } bölümü yeniden bağlanınca geçerli olur
   *[other_service] { $service ->
            [unnamed] { -unnamed-service } yeniden bağlanınca geçerli olur
           *[other] “{ $service }” hizmeti yeniden bağlanınca geçerli olur
        }
    [plexus] { -service-connections } bölümü yeniden bağlanınca geçerli olur
    [prefrontal] { -agent-coordination } bölümü yeniden bağlanınca geçerli olur
    [striatum] { -ai-model-routing } bölümü yeniden bağlanınca geçerli olur
    [mcp] { -mcp-gateway } bölümü yeniden bağlanınca geçerli olur
    [synapse] { -local-ai-engine } bölümü yeniden bağlanınca geçerli olur
    [thalamus] { -third-party-harnesses } bölümü yeniden bağlanınca geçerli olur
    [wernicke] { -chat-bots } bölümü yeniden bağlanınca geçerli olur
}
applies_restart = { $module ->
    [aft] { -agent-foundational-toolkit } bölümü yeniden başlayınca geçerli olur
    [astrocyte] { -spending-tracker } bölümü yeniden başlayınca geçerli olur
    [basal] { -automations } bölümü yeniden başlayınca geçerli olur
    [broca] { -model-runner } bölümü yeniden başlayınca geçerli olur
    [callosum] { -connected-devices } bölümü yeniden başlayınca geçerli olur
    [cerebellum] { -browser-and-computer-use } bölümü yeniden başlayınca geçerli olur
    [cingulate] { -approvals } bölümü yeniden başlayınca geçerli olur
    [ckbus] { -message-bus } bölümü yeniden başlayınca geçerli olur
    [claustrum] { -credential-vault } bölümü yeniden başlayınca geçerli olur
    [colliculus] { -voice-and-media } bölümü yeniden başlayınca geçerli olur
    [core] { -cortexkit } yeniden başlayınca geçerli olur
    [engram] { -backup-and-restore } bölümü yeniden başlayınca geçerli olur
    [entorhinal] { -fonsos-and-projects } bölümü yeniden başlayınca geçerli olur
    [fusiform] { -model-catalog } bölümü yeniden başlayınca geçerli olur
    [inspect] { -process-inspector } bölümü yeniden başlayınca geçerli olur
    [insula] { -usage-limits } bölümü yeniden başlayınca geçerli olur
    [magic_context] { -context-and-memory-manager } bölümü yeniden başlayınca geçerli olur
    [motor] { -remote-builds } bölümü yeniden başlayınca geçerli olur
    [nats_hub] { -message-bus-hub } bölümü yeniden başlayınca geçerli olur
    [nats_server] { -message-bus-server } bölümü yeniden başlayınca geçerli olur
    [occipital] { -chat-views } bölümü yeniden başlayınca geçerli olur
   *[other_service] { $service ->
            [unnamed] { -unnamed-service } yeniden başlayınca geçerli olur
           *[other] “{ $service }” hizmeti yeniden başlayınca geçerli olur
        }
    [plexus] { -service-connections } bölümü yeniden başlayınca geçerli olur
    [prefrontal] { -agent-coordination } bölümü yeniden başlayınca geçerli olur
    [striatum] { -ai-model-routing } bölümü yeniden başlayınca geçerli olur
    [mcp] { -mcp-gateway } bölümü yeniden başlayınca geçerli olur
    [synapse] { -local-ai-engine } bölümü yeniden başlayınca geçerli olur
    [thalamus] { -third-party-harnesses } bölümü yeniden başlayınca geçerli olur
    [wernicke] { -chat-bots } bölümü yeniden başlayınca geçerli olur
}
applies_unknown = Ne zaman geçerli olacağı bilinmiyor
changed_by = { $asker ->
    [worker] { $fonso ->
        [unnamed] Bir Fonsonun yardımcı ajanı değiştirdi
       *[other] { $fonso } için çalışan bir yardımcı ajan değiştirdi
    }
    [quick] Bir hızlı sohbette değiştirildi
   *[other] { $fonso ->
        [unnamed] Bir Fonso değiştirdi
       *[other] { $fonso } değiştirdi
    }
}
changed_others = Bunu bir kişi veya başka bir program da değiştirdi.
changed_unknown = Bunu kimin değiştirdiği bilinmiyor.
changed_while = { $asker ->
    [worker] { $fonso ->
        [unnamed] Ayar, bir Fonsonun yardımcı ajanının komutu çalışırken değişti.
       *[other] Ayar, { $fonso } için çalışan bir yardımcı ajanın komutu çalışırken değişti.
    }
    [quick] Ayar, bir hızlı sohbetteki komut çalışırken değişti.
   *[other] { $fonso ->
        [unnamed] Ayar, bir Fonsonun komutu çalışırken değişti.
       *[other] Ayar, { $fonso } adlı Fonsonun komutu çalışırken değişti.
    }
}
changed_wrote = { $asker ->
    [worker] Yardımcı ajan şunu yazdı: “{ $text }”
    [quick] Hızlı sohbette şu yazıldı: “{ $text }”
   *[other] { $fonso ->
        [unnamed] Bir Fonso şunu yazdı: “{ $text }”
       *[other] { $fonso } şunu yazdı: “{ $text }”
    }
}
effect_core = { $home ->
    [unnamed] Bilgisayarda CortexKit yeniden başlatılır
   *[other] { $home } bilgisayarında CortexKit yeniden başlatılır
}
effect_goes_back = Ayarlar daha eski bir sürüme döner.
effect_matches = Ardından bilgisayar yeni ayarları uygular. Bu ayarlara göre bazı CortexKit bölümleri başlatılabilir, durdurulabilir veya yeniden başlatılabilir.
effect_reconnect = { $module ->
    [aft] { -agent-foundational-toolkit } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [astrocyte] { -spending-tracker } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [basal] { -automations } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [broca] { -model-runner } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [callosum] { -connected-devices } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [cerebellum] { -browser-and-computer-use } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [cingulate] { -approvals } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [ckbus] { -message-bus } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [claustrum] { -credential-vault } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [colliculus] { -voice-and-media } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [core] { -cortexkit } yazılımının açık bağlantıları kapanıp yeniden açılır.
    [engram] { -backup-and-restore } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [entorhinal] { -fonsos-and-projects } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [fusiform] { -model-catalog } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [inspect] { -process-inspector } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [insula] { -usage-limits } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [magic_context] { -context-and-memory-manager } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [motor] { -remote-builds } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [nats_hub] { -message-bus-hub } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [nats_server] { -message-bus-server } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [occipital] { -chat-views } bölümünün açık bağlantıları kapanıp yeniden açılır.
   *[other_service] { $service ->
            [unnamed] { -unnamed-service(case: "genitive") } açık bağlantıları kapanıp yeniden açılır.
           *[other] “{ $service }” hizmetinin açık bağlantıları kapanıp yeniden açılır.
        }
    [plexus] { -service-connections } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [prefrontal] { -agent-coordination } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [striatum] { -ai-model-routing } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [mcp] { -mcp-gateway } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [synapse] { -local-ai-engine } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [thalamus] { -third-party-harnesses } bölümünün açık bağlantıları kapanıp yeniden açılır.
    [wernicke] { -chat-bots } bölümünün açık bağlantıları kapanıp yeniden açılır.
}
effect_restart = { $module ->
    [aft] { -agent-foundational-toolkit } bölümü yeniden başlatılır
    [astrocyte] { -spending-tracker } bölümü yeniden başlatılır
    [basal] { -automations } bölümü yeniden başlatılır
    [broca] { -model-runner } bölümü yeniden başlatılır
    [callosum] { -connected-devices } bölümü yeniden başlatılır
    [cerebellum] { -browser-and-computer-use } bölümü yeniden başlatılır
    [cingulate] { -approvals } bölümü yeniden başlatılır
    [ckbus] { -message-bus } bölümü yeniden başlatılır
    [claustrum] { -credential-vault } bölümü yeniden başlatılır
    [colliculus] { -voice-and-media } bölümü yeniden başlatılır
    [core] { -cortexkit } yeniden başlatılır
    [engram] { -backup-and-restore } bölümü yeniden başlatılır
    [entorhinal] { -fonsos-and-projects } bölümü yeniden başlatılır
    [fusiform] { -model-catalog } bölümü yeniden başlatılır
    [inspect] { -process-inspector } bölümü yeniden başlatılır
    [insula] { -usage-limits } bölümü yeniden başlatılır
    [magic_context] { -context-and-memory-manager } bölümü yeniden başlatılır
    [motor] { -remote-builds } bölümü yeniden başlatılır
    [nats_hub] { -message-bus-hub } bölümü yeniden başlatılır
    [nats_server] { -message-bus-server } bölümü yeniden başlatılır
    [occipital] { -chat-views } bölümü yeniden başlatılır
   *[other_service] { $service ->
            [unnamed] { -unnamed-service } yeniden başlatılır
           *[other] “{ $service }” hizmeti yeniden başlatılır
        }
    [plexus] { -service-connections } bölümü yeniden başlatılır
    [prefrontal] { -agent-coordination } bölümü yeniden başlatılır
    [striatum] { -ai-model-routing } bölümü yeniden başlatılır
    [mcp] { -mcp-gateway } bölümü yeniden başlatılır
    [synapse] { -local-ai-engine } bölümü yeniden başlatılır
    [thalamus] { -third-party-harnesses } bölümü yeniden başlatılır
    [wernicke] { -chat-bots } bölümü yeniden başlatılır
}
effect_together = { $module ->
    [aft] { -agent-foundational-toolkit } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [astrocyte] { -spending-tracker } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [basal] { -automations } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [broca] { -model-runner } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [callosum] { -connected-devices } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [cerebellum] { -browser-and-computer-use } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [cingulate] { -approvals } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [ckbus] { -message-bus } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [claustrum] { -credential-vault } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [colliculus] { -voice-and-media } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [core] { -cortexkit } yazılımının tüm yeni ayarları aynı anda geçerli olur.
    [engram] { -backup-and-restore } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [entorhinal] { -fonsos-and-projects } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [fusiform] { -model-catalog } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [inspect] { -process-inspector } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [insula] { -usage-limits } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [magic_context] { -context-and-memory-manager } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [motor] { -remote-builds } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [nats_hub] { -message-bus-hub } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [nats_server] { -message-bus-server } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [occipital] { -chat-views } bölümünün tüm yeni ayarları aynı anda geçerli olur.
   *[other_service] { $service ->
            [unnamed] { -unnamed-service(case: "genitive") } tüm yeni ayarları aynı anda geçerli olur.
           *[other] “{ $service }” hizmetinin tüm yeni ayarları aynı anda geçerli olur.
        }
    [plexus] { -service-connections } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [prefrontal] { -agent-coordination } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [striatum] { -ai-model-routing } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [mcp] { -mcp-gateway } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [synapse] { -local-ai-engine } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [thalamus] { -third-party-harnesses } bölümünün tüm yeni ayarları aynı anda geçerli olur.
    [wernicke] { -chat-bots } bölümünün tüm yeni ayarları aynı anda geçerli olur.
}
effect_waits_core = { $home ->
    [unnamed] Bilgisayarda CortexKit yeniden başlayana kadar bekler.
   *[other] { $home } bilgisayarında CortexKit yeniden başlayana kadar bekler.
}
effect_waits_start = { $module ->
    [aft] { -agent-foundational-toolkit } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [astrocyte] { -spending-tracker } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [basal] { -automations } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [broca] { -model-runner } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [callosum] { -connected-devices } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [cerebellum] { -browser-and-computer-use } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [cingulate] { -approvals } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [ckbus] { -message-bus } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [claustrum] { -credential-vault } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [colliculus] { -voice-and-media } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [core] { -cortexkit } çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [engram] { -backup-and-restore } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [entorhinal] { -fonsos-and-projects } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [fusiform] { -model-catalog } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [inspect] { -process-inspector } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [insula] { -usage-limits } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [magic_context] { -context-and-memory-manager } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [motor] { -remote-builds } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [nats_hub] { -message-bus-hub } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [nats_server] { -message-bus-server } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [occipital] { -chat-views } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
   *[other_service] { $service ->
            [unnamed] { -unnamed-service } çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
           *[other] “{ $service }” hizmeti çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
        }
    [plexus] { -service-connections } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [prefrontal] { -agent-coordination } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [striatum] { -ai-model-routing } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [mcp] { -mcp-gateway } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [synapse] { -local-ai-engine } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [thalamus] { -third-party-harnesses } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
    [wernicke] { -chat-bots } bölümü çalışmıyor, bu yüzden değişiklik o başlayana kadar bekler.
}
file_adopts = Bu dosyayı şu anki hâliyle kabul eder
file_gone = Bu dosyanın zaten kaldırıldığını kabul eder
file_writes = Bu dosyayı değiştirir
folders_projects = Projeler
policy_file = { $module ->
    [aft] { -agent-foundational-toolkit } bölümünün ayar dosyası
    [astrocyte] { -spending-tracker } bölümünün ayar dosyası
    [basal] { -automations } bölümünün ayar dosyası
    [broca] { -model-runner } bölümünün ayar dosyası
    [callosum] { -connected-devices } bölümünün ayar dosyası
    [cerebellum] { -browser-and-computer-use } bölümünün ayar dosyası
    [cingulate] { -approvals } bölümünün ayar dosyası
    [ckbus] { -message-bus } bölümünün ayar dosyası
    [claustrum] { -credential-vault } bölümünün ayar dosyası
    [colliculus] { -voice-and-media } bölümünün ayar dosyası
    [core] { -cortexkit } yazılımının ayar dosyası
    [engram] { -backup-and-restore } bölümünün ayar dosyası
    [entorhinal] { -fonsos-and-projects } bölümünün ayar dosyası
    [fusiform] { -model-catalog } bölümünün ayar dosyası
    [inspect] { -process-inspector } bölümünün ayar dosyası
    [insula] { -usage-limits } bölümünün ayar dosyası
    [magic_context] { -context-and-memory-manager } bölümünün ayar dosyası
    [motor] { -remote-builds } bölümünün ayar dosyası
    [nats_hub] { -message-bus-hub } bölümünün ayar dosyası
    [nats_server] { -message-bus-server } bölümünün ayar dosyası
    [occipital] { -chat-views } bölümünün ayar dosyası
   *[other_service] { $service ->
            [unnamed] { -unnamed-service(case: "genitive") } ayar dosyası
           *[other] “{ $service }” hizmetinin ayar dosyası
        }
    [plexus] { -service-connections } bölümünün ayar dosyası
    [prefrontal] { -agent-coordination } bölümünün ayar dosyası
    [striatum] { -ai-model-routing } bölümünün ayar dosyası
    [mcp] { -mcp-gateway } bölümünün ayar dosyası
    [synapse] { -local-ai-engine } bölümünün ayar dosyası
    [thalamus] { -third-party-harnesses } bölümünün ayar dosyası
    [wernicke] { -chat-bots } bölümünün ayar dosyası
}
policy_hidden = Bu değişiyor, ama içeriği gizli olduğu için burada gösterilemiyor.
policy_own = CortexKit yazılımının kendi ayarları
policy_permissions = { $module ->
    [aft] { -agent-foundational-toolkit } bölümünün bildirdiği ihtiyaçlar
    [astrocyte] { -spending-tracker } bölümünün bildirdiği ihtiyaçlar
    [basal] { -automations } bölümünün bildirdiği ihtiyaçlar
    [broca] { -model-runner } bölümünün bildirdiği ihtiyaçlar
    [callosum] { -connected-devices } bölümünün bildirdiği ihtiyaçlar
    [cerebellum] { -browser-and-computer-use } bölümünün bildirdiği ihtiyaçlar
    [cingulate] { -approvals } bölümünün bildirdiği ihtiyaçlar
    [ckbus] { -message-bus } bölümünün bildirdiği ihtiyaçlar
    [claustrum] { -credential-vault } bölümünün bildirdiği ihtiyaçlar
    [colliculus] { -voice-and-media } bölümünün bildirdiği ihtiyaçlar
    [core] { -cortexkit } yazılımının bildirdiği ihtiyaçlar
    [engram] { -backup-and-restore } bölümünün bildirdiği ihtiyaçlar
    [entorhinal] { -fonsos-and-projects } bölümünün bildirdiği ihtiyaçlar
    [fusiform] { -model-catalog } bölümünün bildirdiği ihtiyaçlar
    [inspect] { -process-inspector } bölümünün bildirdiği ihtiyaçlar
    [insula] { -usage-limits } bölümünün bildirdiği ihtiyaçlar
    [magic_context] { -context-and-memory-manager } bölümünün bildirdiği ihtiyaçlar
    [motor] { -remote-builds } bölümünün bildirdiği ihtiyaçlar
    [nats_hub] { -message-bus-hub } bölümünün bildirdiği ihtiyaçlar
    [nats_server] { -message-bus-server } bölümünün bildirdiği ihtiyaçlar
    [occipital] { -chat-views } bölümünün bildirdiği ihtiyaçlar
   *[other_service] { $service ->
            [unnamed] { -unnamed-service(case: "genitive") } bildirdiği ihtiyaçlar
           *[other] “{ $service }” hizmetinin bildirdiği ihtiyaçlar
        }
    [plexus] { -service-connections } bölümünün bildirdiği ihtiyaçlar
    [prefrontal] { -agent-coordination } bölümünün bildirdiği ihtiyaçlar
    [striatum] { -ai-model-routing } bölümünün bildirdiği ihtiyaçlar
    [mcp] { -mcp-gateway } bölümünün bildirdiği ihtiyaçlar
    [synapse] { -local-ai-engine } bölümünün bildirdiği ihtiyaçlar
    [thalamus] { -third-party-harnesses } bölümünün bildirdiği ihtiyaçlar
    [wernicke] { -chat-bots } bölümünün bildirdiği ihtiyaçlar
}
policy_program = { $module ->
    [aft] { -agent-foundational-toolkit } bölümünün onaylı programı
    [astrocyte] { -spending-tracker } bölümünün onaylı programı
    [basal] { -automations } bölümünün onaylı programı
    [broca] { -model-runner } bölümünün onaylı programı
    [callosum] { -connected-devices } bölümünün onaylı programı
    [cerebellum] { -browser-and-computer-use } bölümünün onaylı programı
    [cingulate] { -approvals } bölümünün onaylı programı
    [ckbus] { -message-bus } bölümünün onaylı programı
    [claustrum] { -credential-vault } bölümünün onaylı programı
    [colliculus] { -voice-and-media } bölümünün onaylı programı
    [core] { -cortexkit } yazılımının onaylı programı
    [engram] { -backup-and-restore } bölümünün onaylı programı
    [entorhinal] { -fonsos-and-projects } bölümünün onaylı programı
    [fusiform] { -model-catalog } bölümünün onaylı programı
    [inspect] { -process-inspector } bölümünün onaylı programı
    [insula] { -usage-limits } bölümünün onaylı programı
    [magic_context] { -context-and-memory-manager } bölümünün onaylı programı
    [motor] { -remote-builds } bölümünün onaylı programı
    [nats_hub] { -message-bus-hub } bölümünün onaylı programı
    [nats_server] { -message-bus-server } bölümünün onaylı programı
    [occipital] { -chat-views } bölümünün onaylı programı
   *[other_service] { $service ->
            [unnamed] { -unnamed-service(case: "genitive") } onaylı programı
           *[other] “{ $service }” hizmetinin onaylı programı
        }
    [plexus] { -service-connections } bölümünün onaylı programı
    [prefrontal] { -agent-coordination } bölümünün onaylı programı
    [striatum] { -ai-model-routing } bölümünün onaylı programı
    [mcp] { -mcp-gateway } bölümünün onaylı programı
    [synapse] { -local-ai-engine } bölümünün onaylı programı
    [thalamus] { -third-party-harnesses } bölümünün onaylı programı
    [wernicke] { -chat-bots } bölümünün onaylı programı
}
policy_same = Bu bölümde ayar değişikliği yok.
program_none = Program yok
program_unreadable = Bu uygulamanın gösteremediği bir şey
replaces_unreadable = { $module ->
    [aft] { $home ->
        [unnamed] Bilgisayardaki { -agent-foundational-toolkit } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -agent-foundational-toolkit } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [astrocyte] { $home ->
        [unnamed] Bilgisayardaki { -spending-tracker } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -spending-tracker } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [basal] { $home ->
        [unnamed] Bilgisayardaki { -automations } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -automations } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [broca] { $home ->
        [unnamed] Bilgisayardaki { -model-runner } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -model-runner } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [callosum] { $home ->
        [unnamed] Bilgisayardaki { -connected-devices } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -connected-devices } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [cerebellum] { $home ->
        [unnamed] Bilgisayardaki { -browser-and-computer-use } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -browser-and-computer-use } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [cingulate] { $home ->
        [unnamed] Bilgisayardaki { -approvals } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -approvals } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [ckbus] { $home ->
        [unnamed] Bilgisayardaki { -message-bus } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -message-bus } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [claustrum] { $home ->
        [unnamed] Bilgisayardaki { -credential-vault } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -credential-vault } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [colliculus] { $home ->
        [unnamed] Bilgisayardaki { -voice-and-media } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -voice-and-media } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [core] { $home ->
        [unnamed] Bilgisayardaki { -cortexkit } yazılımının ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -cortexkit } yazılımının ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [engram] { $home ->
        [unnamed] Bilgisayardaki { -backup-and-restore } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -backup-and-restore } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [entorhinal] { $home ->
        [unnamed] Bilgisayardaki { -fonsos-and-projects } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -fonsos-and-projects } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [fusiform] { $home ->
        [unnamed] Bilgisayardaki { -model-catalog } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -model-catalog } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [inspect] { $home ->
        [unnamed] Bilgisayardaki { -process-inspector } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -process-inspector } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [insula] { $home ->
        [unnamed] Bilgisayardaki { -usage-limits } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -usage-limits } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [magic_context] { $home ->
        [unnamed] Bilgisayardaki { -context-and-memory-manager } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -context-and-memory-manager } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [motor] { $home ->
        [unnamed] Bilgisayardaki { -remote-builds } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -remote-builds } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [nats_hub] { $home ->
        [unnamed] Bilgisayardaki { -message-bus-hub } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -message-bus-hub } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [nats_server] { $home ->
        [unnamed] Bilgisayardaki { -message-bus-server } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -message-bus-server } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [occipital] { $home ->
        [unnamed] Bilgisayardaki { -chat-views } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -chat-views } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
   *[other_service] { $service ->
            [unnamed] { $home ->
                [unnamed] Bilgisayardaki { -unnamed-service(case: "genitive_inside") } ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
               *[other] { $home } bilgisayarındaki { -unnamed-service(case: "genitive_inside") } ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
            }
           *[other] { $home ->
                [unnamed] Bilgisayardaki “{ $service }” hizmetinin ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
               *[other] { $home } bilgisayarındaki “{ $service }” hizmetinin ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
            }
        }
    [plexus] { $home ->
        [unnamed] Bilgisayardaki { -service-connections } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -service-connections } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [prefrontal] { $home ->
        [unnamed] Bilgisayardaki { -agent-coordination } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -agent-coordination } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [striatum] { $home ->
        [unnamed] Bilgisayardaki { -ai-model-routing } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -ai-model-routing } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [mcp] { $home ->
        [unnamed] Bilgisayardaki { -mcp-gateway } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -mcp-gateway } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [synapse] { $home ->
        [unnamed] Bilgisayardaki { -local-ai-engine } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -local-ai-engine } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [thalamus] { $home ->
        [unnamed] Bilgisayardaki { -third-party-harnesses } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -third-party-harnesses } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
    [wernicke] { $home ->
        [unnamed] Bilgisayardaki { -chat-bots } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
       *[other] { $home } bilgisayarındaki { -chat-bots } bölümünün ayarları okunamıyor. Onaylarsanız bu ayarların tamamı yenileriyle değiştirilir.
    }
}
safety_from_to = { WORDS($before, -safety-level) } → { WORDS($after, -safety-level) }
safety_value = { WORDS($after, -safety-level) }
scope_project = Proje
scope_workspace = Çalışma alanı
settings_empty = boş
settings_exact = Değerlerin tam hâli
settings_files = Ayar dosyaları
settings_hidden = gizli bir değer
settings_hidden_other = başka bir gizli değer
settings_hidden_same = aynı gizli değer
settings_hidden_unknown = gizli, değişti mi bilinmiyor
settings_in_group = { $group }: { $setting }
settings_keep_note = Onaylı ayarları korursanız dosya olduğu gibi kalır, içindeki yeni değerler ise geçerli olmaz.
settings_loosens = Bir korumayı zayıflatır
settings_no = kapalı
settings_not_set = ayarlanmamış
settings_not_shown = Bu uygulamanın gösteremediği bölümler
settings_programs = Çalışacak programlar
settings_safety = Güvenlik düzeyi

settings_value_after = Sonra

settings_value_before = Önce

settings_value_no_entries = öğe yok

settings_value_off = Kapalı

settings_value_on = Açık

settings_when = Ne zaman geçerli olur
settings_yes = açık
source = Kaynak kod
source_default = Varsayılan
source_project = Proje ayarı
source_unknown = Bu uygulamanın bilmediği bir yerden geliyor
source_workspace = Çalışma alanı ayarı
source_yours = Sizin ayarınız
starts_changed_active = Şu anda daha eski bir programla çalışıyor. Bu plandaki programla yeniden başlatılır.
starts_changed_target = Programı o sürümden bu yana değişti. Şu anda diskte olan programla yeniden başlatılır.
module_title = { $module ->
    [aft] { -agent-foundational-toolkit }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [broca] { -model-runner }
    [callosum] { -connected-devices }
    [cerebellum] { -browser-and-computer-use }
    [cingulate] { -approvals }
    [ckbus] { -message-bus }
    [claustrum] { -credential-vault }
    [colliculus] { -voice-and-media }
    [core] { -cortexkit }
    [engram] { -backup-and-restore }
    [entorhinal] { -fonsos-and-projects }
    [fusiform] { -model-catalog }
    [inspect] { -process-inspector }
    [insula] { -usage-limits }
    [magic_context] { -context-and-memory-manager }
    [motor] { -remote-builds }
    [nats_hub] { -message-bus-hub }
    [nats_server] { -message-bus-server }
    [occipital] { -chat-views }
   *[other_service] { $service ->
            [unnamed] { -unnamed-service }
           *[other] { $service }
        }
    [plexus] { -service-connections }
    [prefrontal] { -agent-coordination }
    [striatum] { -ai-model-routing }
    [mcp] { -mcp-gateway }
    [synapse] { -local-ai-engine }
    [thalamus] { -third-party-harnesses }
    [wernicke] { -chat-bots }
}
