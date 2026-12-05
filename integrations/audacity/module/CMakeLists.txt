set( SOURCES OpenCCStemReceiver.cpp )
set( LIBRARIES PRIVATE Audacity rapidjson::rapidjson )
audacity_module( mod-opencc-stems "${SOURCES}" "${LIBRARIES}" "" "" )
