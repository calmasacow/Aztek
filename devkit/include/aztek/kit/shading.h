// Aztek plug-in kit: shading function sets. Written for Aztek from the public API reference; see devkit/README.md.
#ifndef AZTEK_KIT_SHADING_H
#define AZTEK_KIT_SHADING_H

#include "scene.h"
#include "math.h"

// The Lambert material's function set.
class MFnLambertShader : public MFnDependencyNode {
public:
    MFnLambertShader();
    MFnLambertShader(MObject& object, MStatus* ReturnStatus = 0);
    MFnLambertShader(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnLambertShader();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = 0);
    short refractedRayDepthLimit(MStatus* ReturnStatus = 0) const;
    MStatus setRefractedRayDepthLimit(const short& new_limit);
    float refractiveIndex(MStatus* ReturnStatus = 0) const;
    MStatus setRefractiveIndex(const float& refractive_index);
    bool rtRefractedColor(MStatus* ReturnStatus = 0) const;
    MStatus setRtRefractedColor(const bool& rt_refracted_color);
    float diffuseCoeff(MStatus* ReturnStatus = 0) const;
    MStatus setDiffuseCoeff(const float& diffuse_coeff);
    MColor color(MStatus* ReturnStatus = 0) const;
    MStatus setColor(const MColor& col);
    MColor transparency(MStatus* ReturnStatus = 0) const;
    MStatus setTransparency(const MColor& transp);
    MColor ambientColor(MStatus* ReturnStatus = 0) const;
    MStatus setAmbientColor(const MColor& ambient_color);
    MColor incandescence(MStatus* ReturnStatus = 0) const;
    MStatus setIncandescence(const MColor& incand);
    float translucenceCoeff(MStatus* ReturnStatus = 0) const;
    MStatus setTranslucenceCoeff(const float& translucence_coeff);
    float glowIntensity(MStatus* ReturnStatus = 0) const;
    MStatus setGlowIntensity(const float& glow_intensity);
    bool hideSource(MStatus* ReturnStatus = 0) const;
    MStatus setHideSource(const bool& hide_source);
};

// The reflective material's function set, shared by Phong and Blinn.
class MFnReflectShader : public MFnLambertShader {
public:
    MFnReflectShader();
    MFnReflectShader(MObject& object, MStatus* ReturnStatus = 0);
    MFnReflectShader(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnReflectShader();
    virtual MFn::Type type() const;
    static const char* className();

    short reflectedRayDepthLimit(MStatus* ReturnStatus = 0) const;
    MStatus setReflectedRayDepthLimit(const short& new_limit);
    MColor specularColor(MStatus* ReturnStatus = 0) const;
    MStatus setSpecularColor(const MColor& specular_color);
    float reflectivity(MStatus* ReturnStatus = 0) const;
    MStatus setReflectivity(const float& reflectivity);
    MColor reflectedColor(MStatus* ReturnStatus = 0) const;
    MStatus setReflectedColor(const MColor& reflected_color);
};

// The Phong material's function set.
class MFnPhongShader : public MFnReflectShader {
public:
    MFnPhongShader();
    MFnPhongShader(MObject& object, MStatus* ReturnStatus = 0);
    MFnPhongShader(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnPhongShader();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = 0);
    float cosPower(MStatus* ReturnStatus = 0) const;
    MStatus setCosPower(const float& cos_power);
};

// The anisotropic material's function set: its two tangent colours, correlation, roughness, rotation, index and
// anisotropic-reflectivity switch.
class MFnAnisotropyShader : public MFnDependencyNode {
public:
    MFnAnisotropyShader();
    MFnAnisotropyShader(MObject& object, MStatus* status = 0);
    MFnAnisotropyShader(const MObject& object, MStatus* status = 0);
    virtual ~MFnAnisotropyShader();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnAnisotropyShader"; }

    MObject create(bool UIvisible = true, MStatus* status = 0);
    MColor tangentUCamera(MStatus* status = 0) const;
    MStatus setTangentUCamera(const MColor& tangent);
    MColor tangentVCamera(MStatus* status = 0) const;
    MStatus setTangentVCamera(const MColor& tangent);
    float correlationX(MStatus* status = 0) const;
    MStatus setCorrelationX(const float& correlation);
    float correlationY(MStatus* status = 0) const;
    MStatus setCorrelationY(const float& correlation);
    float roughness(MStatus* status = 0) const;
    MStatus setRoughness(const float& roughness);
    float rotateAngle(MStatus* status = 0) const;
    MStatus setRotateAngle(const float& angle);
    float refractiveIndex(MStatus* status = 0) const;
    MStatus setRefractiveIndex(const float& index);
    bool anisotropicReflectivity(MStatus* status = 0) const;
    MStatus setAnisotropicReflectivity(const bool& anisotropicReflectivity);
};

// The Blinn material's function set: the reflective base plus eccentricity and specular roll-off.
class MFnBlinnShader : public MFnReflectShader {
public:
    MFnBlinnShader();
    MFnBlinnShader(MObject& object, MStatus* ReturnStatus = 0);
    MFnBlinnShader(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnBlinnShader();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = 0);
    float eccentricity(MStatus* ReturnStatus = 0) const;
    MStatus setEccentricity(const float& eccentricity);
    float specularRollOff(MStatus* ReturnStatus = 0) const;
    MStatus setSpecularRollOff(const float& specular_rolloff);
};

// The PhongE material's function set: roughness, highlight size and whiteness.
class MFnPhongEShader : public MFnDependencyNode {
public:
    MFnPhongEShader();
    MFnPhongEShader(MObject& object, MStatus* ReturnStatus = 0);
    MFnPhongEShader(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnPhongEShader();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = 0);
    float roughness(MStatus* ReturnStatus = 0) const;
    MStatus setRoughness(const float& roughness);
    float highlightSize(MStatus* ReturnStatus = 0) const;
    MStatus setHighlightSize(const float& highlight_size);
    MColor whiteness(MStatus* ReturnStatus = 0) const;
    MStatus setWhiteness(const MColor& whiteness);
};

// The layered material's function set: a compositing flag plus per-layer colour, transparency and glow.
class MFnLayeredShader : public MFnDependencyNode {
public:
    MFnLayeredShader();
    MFnLayeredShader(MObject& object, MStatus* ReturnStatus = 0);
    MFnLayeredShader(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnLayeredShader();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = 0);
    short compositingFlag(MStatus* ReturnStatus = 0) const;
    MStatus setCompositingFlag(const short& cflag);
    MColor color(unsigned int lIndex = 0, MStatus* ReturnStatus = 0) const;
    MStatus setColor(const MColor& col, unsigned int lIndex = 0);
    MColor transparency(unsigned int lIndex = 0, MStatus* ReturnStatus = 0) const;
    MStatus setTransparency(const MColor& transp, unsigned int lIndex = 0);
    MColor glowColor(unsigned int lIndex = 0, MStatus* ReturnStatus = 0) const;
    MStatus setGlowColor(const MColor& glow_color, unsigned int lIndex = 0);
    MColor hardwareColor(MStatus* ReturnStatus = 0) const;
    MStatus setHardwareColor(const MColor& hardware_color);
    MColor hardwareShader(MStatus* ReturnStatus = 0) const;
    MStatus setHardwareShader(const MColor& hardware_shader);
};

class MFnStandardSurfaceShader : public MFnDependencyNode {
public:
    MFnStandardSurfaceShader();
    MFnStandardSurfaceShader(MObject& object, MStatus* ReturnStatus = NULL);
    MFnStandardSurfaceShader(const MObject& object, MStatus* ReturnStatus = NULL);
    virtual ~MFnStandardSurfaceShader();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnStandardSurfaceShader"; }

    MObject create(bool UIvisible = true, MStatus* ReturnStatus = NULL);

    float base(MStatus* ReturnStatus = NULL) const;
    MStatus setBase(const float& base);
    MColor baseColor(MStatus* ReturnStatus = NULL) const;
    MStatus setBaseColor(const MColor& base_color);
    float diffuseRoughness(MStatus* ReturnStatus = NULL) const;
    MStatus setDiffuseRoughness(const float& diffuse_roughness);
    float metalness(MStatus* ReturnStatus = NULL) const;
    MStatus setMetalness(const float& metalness);
    float specular(MStatus* ReturnStatus = NULL) const;
    MStatus setSpecular(const float& specular);
    MColor specularColor(MStatus* ReturnStatus = NULL) const;
    MStatus setSpecularColor(const MColor& specular_color);
    float specularRoughness(MStatus* ReturnStatus = NULL) const;
    MStatus setSpecularRoughness(const float& specular_roughness);
    float specularIOR(MStatus* ReturnStatus = NULL) const;
    MStatus setSpecularIOR(const float& specular_i_o_r);
    float specularAnisotropy(MStatus* ReturnStatus = NULL) const;
    MStatus setSpecularAnisotropy(const float& specular_anisotropy);
    float specularRotation(MStatus* ReturnStatus = NULL) const;
    MStatus setSpecularRotation(const float& specular_rotation);
    float transmission(MStatus* ReturnStatus = NULL) const;
    MStatus setTransmission(const float& transmission);
    MColor transmissionColor(MStatus* ReturnStatus = NULL) const;
    MStatus setTransmissionColor(const MColor& transmission_color);
    float transmissionDepth(MStatus* ReturnStatus = NULL) const;
    MStatus setTransmissionDepth(const float& transmission_depth);
    MColor transmissionScatter(MStatus* ReturnStatus = NULL) const;
    MStatus setTransmissionScatter(const MColor& transmission_scatter);
    float transmissionScatterAnisotropy(MStatus* ReturnStatus = NULL) const;
    MStatus setTransmissionScatterAnisotropy(const float& transmission_scatter_anisotropy);
    float transmissionDispersion(MStatus* ReturnStatus = NULL) const;
    MStatus setTransmissionDispersion(const float& transmission_dispersion);
    float transmissionExtraRoughness(MStatus* ReturnStatus = NULL) const;
    MStatus setTransmissionExtraRoughness(const float& transmission_extra_roughness);
    float subsurface(MStatus* ReturnStatus = NULL) const;
    MStatus setSubsurface(const float& subsurface);
    MColor subsurfaceColor(MStatus* ReturnStatus = NULL) const;
    MStatus setSubsurfaceColor(const MColor& subsurface_color);
    MColor subsurfaceRadius(MStatus* ReturnStatus = NULL) const;
    MStatus setSubsurfaceRadius(const MColor& subsurface_radius);
    float subsurfaceScale(MStatus* ReturnStatus = NULL) const;
    MStatus setSubsurfaceScale(const float& subsurface_scale);
    float subsurfaceAnisotropy(MStatus* ReturnStatus = NULL) const;
    MStatus setSubsurfaceAnisotropy(const float& subsurface_anisotropy);
    float coat(MStatus* ReturnStatus = NULL) const;
    MStatus setCoat(const float& coat);
    MColor coatColor(MStatus* ReturnStatus = NULL) const;
    MStatus setCoatColor(const MColor& coat_color);
    float coatRoughness(MStatus* ReturnStatus = NULL) const;
    MStatus setCoatRoughness(const float& coat_roughness);
    float coatIOR(MStatus* ReturnStatus = NULL) const;
    MStatus setCoatIOR(const float& coat_i_o_r);
    float coatAnisotropy(MStatus* ReturnStatus = NULL) const;
    MStatus setCoatAnisotropy(const float& coat_anisotropy);
    float coatRotation(MStatus* ReturnStatus = NULL) const;
    MStatus setCoatRotation(const float& coat_rotation);
    float coatAffectColor(MStatus* ReturnStatus = NULL) const;
    MStatus setCoatAffectColor(const float& coat_affect_color);
    float coatAffectRoughness(MStatus* ReturnStatus = NULL) const;
    MStatus setCoatAffectRoughness(const float& coat_affect_roughness);
    float sheen(MStatus* ReturnStatus = NULL) const;
    MStatus setSheen(const float& sheen);
    MColor sheenColor(MStatus* ReturnStatus = NULL) const;
    MStatus setSheenColor(const MColor& sheen_color);
    float sheenRoughness(MStatus* ReturnStatus = NULL) const;
    MStatus setSheenRoughness(const float& sheen_roughness);
    float emission(MStatus* ReturnStatus = NULL) const;
    MStatus setEmission(const float& emission);
    MColor emissionColor(MStatus* ReturnStatus = NULL) const;
    MStatus setEmissionColor(const MColor& emission_color);
    float thinFilmThickness(MStatus* ReturnStatus = NULL) const;
    MStatus setThinFilmThickness(const float& thin_film_thickness);
    float thinFilmIOR(MStatus* ReturnStatus = NULL) const;
    MStatus setThinFilmIOR(const float& thin_film_i_o_r);
    bool thinWalled(MStatus* ReturnStatus = NULL) const;
    MStatus setThinWalled(const bool& thin_walled);
    MColor opacity(MStatus* ReturnStatus = NULL) const;
    MStatus setOpacity(const MColor& opacity);

private:
    MPlug attributePlug(const char* name, MStatus* status = NULL) const;
    float getFloat(const char* name, MStatus* status) const;
    MStatus setFloat(const char* name, float value);
    MColor getColor(const char* name, MStatus* status) const;
    MStatus setColor(const char* name, const MColor& value);
    bool getBool(const char* name, MStatus* status) const;
    MStatus setBool(const char* name, bool value);
};

#endif
