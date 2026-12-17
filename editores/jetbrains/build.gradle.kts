// Plugin do Gandr para as IDEs da JetBrains (Rider, IntelliJ IDEA, PyCharm,
// WebStorm, CLion...): tipo de arquivo com ícone, realce pela gramática
// TextMate da extensão do VS Code, servidor de linguagem (gandr lsp) e
// depurador pelo LSP4IJ e configuração de execução.
//
//   ./gradlew buildPlugin    gera build/distributions/gandr-jetbrains-<versão>.zip
//   ./gradlew test           testes do plugin dentro de uma IDE sem tela
//   ./gradlew verifyPlugin   confere a compatibilidade com o Rider e o IntelliJ
//   ./gradlew runIde         abre uma IDE de teste com o plugin instalado
//
// Veja editores/jetbrains/LEIA-ME.md.

import org.jetbrains.intellij.platform.gradle.IntelliJPlatformType
import org.jetbrains.intellij.platform.gradle.TestFrameworkType

plugins {
    java
    id("org.jetbrains.intellij.platform") version "2.20.1"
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
    // a plataforma de testes precisa do opentest4j mesmo nos testes JUnit 4
    testImplementation("org.opentest4j:opentest4j:1.3.0")
}

intellijPlatform {
    // o índice de busca das configurações abre uma IDE inteira só para isso
    buildSearchableOptions = false

    pluginConfiguration {
        id = providers.gradleProperty("idPlugin")
        name = "Gandr"
        version = providers.gradleProperty("versaoPlugin")
        ideaVersion {
            sinceBuild = providers.gradleProperty("desdeBuild")
            // sem teto: o plugin só usa APIs estáveis, e o verifyPlugin confere
            // cada versão nova do Rider e do IntelliJ no CI
            untilBuild = provider { null }
        }
    }

    pluginVerification {
        ides {
            // -PidesVerificar=RD:2026.3,IU:2026.3 (o CI passa as últimas versões);
            // sem a propriedade, a versão em que o plugin é compilado
            val lista = providers.gradleProperty("idesVerificar").orNull
            if (lista.isNullOrBlank()) {
                create(IntelliJPlatformType.IntellijIdeaCommunity, providers.gradleProperty("plataformaVersao").get())
            } else {
                lista.split(",").map { it.trim() }.filter { it.isNotEmpty() }.forEach { item ->
                    val (codigo, versao) = item.split(":", limit = 2)
                    create(IntelliJPlatformType.fromCode(codigo), versao)
                }
            }
        }
    }

    // Publicação (não rode sem a decisão do dono do projeto):
    //   GANDR_JETBRAINS_TOKEN=... ./gradlew publishPlugin
    publishing {
        token = providers.environmentVariable("GANDR_JETBRAINS_TOKEN")
    }
}

// A gramática TextMate é a mesma da extensão do VS Code: o pacote
// textmate/gandr/ é montado a partir de editores/vscode na hora de construir,
// para não haver duas cópias no repositório.
val vscode = layout.projectDirectory.dir("../vscode")

val pacoteTextMate = tasks.register<Sync>("pacoteTextMate") {
    description = "Monta o pacote TextMate a partir da extensão do VS Code."
    into(layout.buildDirectory.dir("textmate/gandr"))
    from(vscode.dir("syntaxes")) {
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
        // pasta do sistema da IDE ao iniciar (o TextMate lê pastas, não .jar)
        from(pacoteTextMate) {
            into("textmate/gandr")
        }
    }

    test {
        testLogging {
            events("passed", "skipped", "failed")
            showStandardStreams = true
            exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
        }
    }

    jar {
        // a versão separa a pasta do pacote TextMate entre versões do plugin
        manifest {
            attributes("Implementation-Version" to project.version)
        }
    }
}
