// Plugin do Gandr para as IDEs da JetBrains (IntelliJ IDEA, PyCharm,
// WebStorm, CLion...): tipo de arquivo com ícone, realce pela gramática
// TextMate da extensão do VS Code, servidor de linguagem e depurador pelo
// LSP4IJ e configuração de execução.
//
//   gradle buildPlugin     gera build/distributions/gandr-jetbrains-<versão>.zip
//   gradle runIde          abre uma IDE de teste com o plugin instalado
//   gradle verifyPlugin    confere a compatibilidade com as versões da IDE
//
// Veja editores/jetbrains/LEIA-ME.md.

import org.jetbrains.intellij.platform.gradle.TestFrameworkType

plugins {
    java
    id("org.jetbrains.intellij.platform") version "2.5.0"
}

group = providers.gradleProperty("grupoPlugin").get()
version = providers.gradleProperty("versaoPlugin").get()

java {
    toolchain {
        languageVersion = JavaLanguageVersion.of(21)
    }
}

repositories {
    mavenCentral()
    intellijPlatform {
        defaultRepositories()
    }
}

dependencies {
    intellijPlatform {
        intellijIdeaCommunity(providers.gradleProperty("plataformaVersao"))
        bundledPlugin("org.jetbrains.plugins.textmate")
        plugin("com.redhat.devtools.lsp4ij", providers.gradleProperty("lsp4ijVersao").get())
        testFramework(TestFrameworkType.Platform)
    }
    testImplementation("junit:junit:4.13.2")
}

intellijPlatform {
    pluginConfiguration {
        id = "gandr.intellij"
        name = "Gandr"
        version = providers.gradleProperty("versaoPlugin")
        ideaVersion {
            sinceBuild = providers.gradleProperty("desdeBuild")
            untilBuild = providers.gradleProperty("ateBuild")
        }
    }
    pluginVerification {
        ides {
            recommended()
        }
    }
    // Publicação (não rode sem a decisão do dono do projeto):
    //   GANDR_JETBRAINS_TOKEN=... gradle publishPlugin
    publishing {
        token = providers.environmentVariable("GANDR_JETBRAINS_TOKEN")
    }
}

// A gramática TextMate é a mesma da extensão do VS Code: o pacote
// textmate/gandr/ é montado a partir de editores/vscode na hora de construir,
// para não haver duas cópias no repositório.
val vscode = layout.projectDirectory.dir("../vscode")

val pacoteTextMate by tasks.registering(Sync::class) {
    description = "Monta o pacote TextMate a partir da extensão do VS Code."
    into(layout.buildDirectory.dir("textmate/gandr"))
    from(vscode.file("syntaxes")) {
        include("*.tmLanguage.json")
        into("syntaxes")
    }
    from(vscode) {
        include("language-configuration*.json")
    }
    from(layout.projectDirectory.file("textmate/package.json"))
}

tasks {
    processResources {
        // vai dentro do .jar, em /textmate/gandr/; o plugin copia para uma
        // pasta temporária ao iniciar (o TextMate lê pastas, não .jar)
        from(pacoteTextMate) {
            into("textmate/gandr")
        }
    }
}
