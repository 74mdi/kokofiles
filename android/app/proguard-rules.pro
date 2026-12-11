# kotlinx.serialization keeps its generated serializers by name
-keepattributes *Annotation*, InnerClasses
-dontnote kotlinx.serialization.**
-keepclassmembers class com.kokofiles.app.data.** { *** Companion; }
-keepclasseswithmembers class com.kokofiles.app.data.** { kotlinx.serialization.KSerializer serializer(...); }
